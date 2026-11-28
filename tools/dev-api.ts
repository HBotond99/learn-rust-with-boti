// @ts-nocheck -- Node-only dev tooling; the project has no @types/node (see vite.config.ts).
// Vite dev-server plugin: gives the *browser* preview (e.g. the Claude window's browser pane)
// the same backend as the desktop app — compile/test tasks and load/save progress.
// Progress is stored in the same state.json the desktop app uses, so both stay in sync.
import type { Plugin } from "vite";
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const root = process.cwd(); // vite is started from the project root
const manifest = path.join(root, "tools", "runner-cli", "Cargo.toml");
const dataDir =
  process.platform === "win32"
    ? path.join(process.env.APPDATA ?? path.join(os.homedir(), "AppData", "Roaming"), "com.boti.learnrust")
    : process.platform === "darwin"
      ? path.join(os.homedir(), "Library", "Application Support", "com.boti.learnrust")
      : path.join(process.env.XDG_DATA_HOME ?? path.join(os.homedir(), ".local", "share"), "com.boti.learnrust");
const statePath = path.join(dataDir, "state.json");

function runner(args: string[], stdin = ""): Promise<string> {
  return new Promise((resolve, reject) => {
    const p = spawn("cargo", ["run", "-q", "--manifest-path", manifest, "--", ...args], { windowsHide: true });
    let out = "";
    let err = "";
    p.stdout.on("data", (d) => (out += d));
    p.stderr.on("data", (d) => (err += d));
    p.on("error", reject);
    p.on("close", () => (out.trim() ? resolve(out) : reject(new Error(err || "runner produced no output"))));
    p.stdin.end(stdin);
  });
}

const cargoBin = path.join(process.env.CARGO_HOME ?? path.join(os.homedir(), ".cargo"), "bin");
const childEnv = { ...process.env, PATH: cargoBin + path.delimiter + (process.env.PATH ?? "") };

// ---- interactive "▶ Run": one program at a time; the page polls for its output
let prog = null; // { id, child, events: [], exited, exit_code, killed }
let progId = 0;
function stopProgram() {
  if (prog && !prog.exited) {
    prog.killed = true;
    prog.child.kill();
  }
}
// same rule as slider_env_key() in runner.rs / env_key() in boti_prelude.rs
const sliderKey = (name) => "BOTI_SLIDER_" + name.replace(/[^A-Za-z0-9]/g, "_").toUpperCase();

function startProgram(exe, sliders = {}) {
  const id = ++progId;
  const env = { ...process.env, RUST_BACKTRACE: "0" };
  for (const [name, value] of Object.entries(sliders)) env[sliderKey(name)] = String(value);
  const child = spawn(exe, [], { cwd: path.dirname(exe), windowsHide: true, env });
  const p = { id, child, events: [], exited: false, exit_code: null, killed: false, total: 0 };
  const push = (stream) => (d) => {
    p.events.push({ stream, text: d.toString("utf8") });
    p.total += d.length;
    if (p.total > 1_000_000 && !p.killed) {
      p.events.push({ stream: "info", text: "\n… stopped: more than 1 MB of output (endless loop?)\n" });
      p.killed = true;
      child.kill();
    }
  };
  child.stdout.on("data", push("stdout"));
  child.stderr.on("data", push("stderr"));
  child.stdin.on("error", () => {});
  child.on("close", (code) => {
    p.exited = true;
    p.exit_code = code;
  });
  prog = p;
  return id;
}

// ---- rust-analyzer for editor autocomplete; the page polls for messages
let lsp = null; // { child, messages: [], buf }
const SEP = String.fromCharCode(13, 10, 13, 10); // "\r\n\r\n" between an LSP header and its body
function lspStart(root) {
  if (lsp) return;
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  fs.writeFileSync(path.join(root, "Cargo.toml"), '[package]\nname = "task"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\n');
  if (!fs.existsSync(path.join(root, "src", "lib.rs"))) fs.writeFileSync(path.join(root, "src", "lib.rs"), "");
  const child = spawn("rust-analyzer", [], { cwd: root, windowsHide: true, env: childEnv });
  const l = { child, messages: [], buf: Buffer.alloc(0) };
  child.stdout.on("data", (d) => {
    l.buf = Buffer.concat([l.buf, d]);
    for (;;) {
      const head = l.buf.indexOf(SEP);
      if (head < 0) break;
      const m = /Content-Length:\s*(\d+)/i.exec(l.buf.subarray(0, head).toString());
      const len = m ? Number(m[1]) : 0;
      if (l.buf.length < head + 4 + len) break;
      l.messages.push(l.buf.subarray(head + 4, head + 4 + len).toString("utf8"));
      l.buf = l.buf.subarray(head + 4 + len);
    }
  });
  child.stderr.on("data", () => {});
  child.on("close", () => (lsp = null));
  lsp = l;
}
function analyzerAvailable(): Promise<boolean> {
  return new Promise((resolve) => {
    const p = spawn("rust-analyzer", ["--version"], { windowsHide: true, env: childEnv });
    p.on("error", () => resolve(false));
    p.on("close", (code) => resolve(code === 0));
  });
}

function body(req: import("node:http").IncomingMessage): Promise<string> {
  return new Promise((resolve) => {
    let s = "";
    req.on("data", (d) => (s += d));
    req.on("end", () => resolve(s));
  });
}

export default function devApi(): Plugin {
  return {
    name: "boti-dev-api",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use(async (req, res, next) => {
        if (!req.url?.startsWith("/api/")) return next();
        const send = (code: number, data: string) => {
          res.statusCode = code;
          res.setHeader("Content-Type", "application/json");
          res.end(data);
        };
        try {
          fs.mkdirSync(dataDir, { recursive: true });
          if (req.url === "/api/state" && req.method === "GET") {
            send(200, fs.existsSync(statePath) ? fs.readFileSync(statePath, "utf8") : "null");
          } else if (req.url === "/api/state" && req.method === "POST") {
            const text = JSON.stringify(JSON.parse(await body(req)), null, 2);
            fs.writeFileSync(statePath + ".tmp", text);
            fs.renameSync(statePath + ".tmp", statePath);
            send(200, "true");
          } else if (req.url === "/api/toolchain") {
            send(200, JSON.stringify((await runner(["--version"])).trim()));
          } else if (req.url === "/api/program/start" && req.method === "POST") {
            stopProgram();
            const reqBody = JSON.parse(await body(req));
            const sliders = reqBody.sliders ?? {};
            delete reqBody.sliders;
            reqBody.mode = "build";
            const out = JSON.parse(await runner([dataDir], JSON.stringify(reqBody)));
            if (out.exe) {
              out.run_id = startProgram(out.exe, sliders);
              delete out.exe;
            }
            send(out.error && out.compiled === undefined ? 500 : 200, JSON.stringify(out));
          } else if (req.url.startsWith("/api/program/poll")) {
            const q = new URL(req.url, "http://x").searchParams;
            const from = Number(q.get("from") ?? 0);
            const p = prog && prog.id === Number(q.get("id")) ? prog : null;
            send(200, JSON.stringify(p ? { events: p.events.slice(from), exited: p.exited, exit_code: p.exit_code, killed: p.killed } : { events: [], exited: true, exit_code: null, killed: true }));
          } else if (req.url === "/api/program/input" && req.method === "POST") {
            const { id, text, eof } = JSON.parse(await body(req));
            if (prog && prog.id === id && !prog.exited) eof ? prog.child.stdin.end() : prog.child.stdin.write(text);
            send(200, "true");
          } else if (req.url === "/api/program/stop" && req.method === "POST") {
            stopProgram();
            send(200, "true");
          } else if (req.url === "/api/lsp/start" && req.method === "POST") {
            if (!lsp && !(await analyzerAvailable())) return send(500, JSON.stringify({ error: "missing: rust-analyzer is not installed" }));
            const root = path.join(dataDir, "lsp");
            lspStart(root);
            send(200, JSON.stringify({ root, from: lsp.messages.length }));
          } else if (req.url === "/api/lsp/send" && req.method === "POST") {
            const msg = await body(req);
            if (!lsp) return send(500, JSON.stringify({ error: "rust-analyzer is not running" }));
            lsp.child.stdin.write(`Content-Length: ${Buffer.byteLength(msg)}${SEP}${msg}`);
            send(200, "true");
          } else if (req.url.startsWith("/api/lsp/poll")) {
            const from = Number(new URL(req.url, "http://x").searchParams.get("from") ?? 0);
            send(200, JSON.stringify({ messages: lsp ? lsp.messages.slice(from) : [], alive: !!lsp }));
          } else if (req.url === "/api/lsp/install" && req.method === "POST") {
            const r = spawn("rustup", ["component", "add", "rust-analyzer", "rust-src"], { windowsHide: true, env: childEnv });
            let log = "";
            r.stderr.on("data", (d) => (log += d));
            r.on("close", (code) => send(code === 0 ? 200 : 500, JSON.stringify(code === 0 ? log : { error: log })));
          } else if ((req.url === "/api/run-task" || req.url === "/api/run-program") && req.method === "POST") {
            const reqBody = JSON.parse(await body(req));
            if (req.url === "/api/run-program") reqBody.mode = "run";
            const out = await runner([dataDir], JSON.stringify(reqBody));
            send(out.includes('"error"') && !out.includes('"compiled"') ? 500 : 200, out);
          } else next();
        } catch (e) {
          send(500, JSON.stringify({ error: String(e) }));
        }
      });
    },
  };
}
