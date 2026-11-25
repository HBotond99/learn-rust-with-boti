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
