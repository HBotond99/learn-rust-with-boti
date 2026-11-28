// Demo QA: content/lessons/<id>/demo.rs is the example `fn main()` that "Add a main()" puts under the
// learner's code, so ▶ Run actually calls the task's functions. For every lesson with a demo, check that
//   1. tools/solutions/<id>.rs + demo compiles and runs to exit code 0 (prints the output), and
//   2. starter.rs + demo compiles (running it may stop at a todo!(), that's expected).
// Usage:  node tools/verify-demos.mjs [lesson-id-filter] [--quiet]

import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const lessons = join(root, "content", "lessons");
const work = join(tmpdir(), "learn-rust-with-boti-demos");
const args = process.argv.slice(2);
const quiet = args.includes("--quiet");
const filter = args.find((a) => !a.startsWith("--")) ?? "";

function cargo(dir, target, sub, input) {
  const r = spawnSync("cargo", [sub, "--quiet"], {
    cwd: dir,
    env: { ...process.env, CARGO_TARGET_DIR: target, CARGO_TERM_COLOR: "never", RUST_BACKTRACE: "0" },
    input: input ?? "",
    encoding: "utf8",
    timeout: 300_000,
  });
  return { ok: r.status === 0, out: `${r.stdout ?? ""}${r.stderr ?? ""}`, stdout: r.stdout ?? "" };
}

function project(name, code) {
  const dir = join(work, name);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(join(dir, "src"), { recursive: true });
  writeFileSync(join(dir, "Cargo.toml"), '[package]\nname = "program"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\n');
  writeFileSync(join(dir, "src", "main.rs"), code);
  return dir;
}

// exactly what the app does: the learner's code, trailing whitespace trimmed, one newline, then the demo
const join2 = (code, demo) => code.replace(/\s*$/, "\n") + "\n" + demo.replace(/\r\n/g, "\n");
// the runner appends the boti module (charts, sliders) after the learner's code: see with_prelude() in runner.rs
const prelude = readFileSync(join(root, "src-tauri", "src", "boti_prelude.rs"), "utf8");
const withPrelude = (code) => code.trimEnd() + "\n" + prelude;

// "@@boti {json}" lines become charts / sliders in the app: show a one-line summary instead of the JSON
function boti(line) {
  if (!line.startsWith("@@boti ")) return line;
  try {
    const m = JSON.parse(line.slice(7));
    if (m.kind === "slider") return `[slider ${m.name} = ${m.value} (${m.min}..${m.max})]`;
    if (m.kind === "plot") {
      const lines = m.series.map((s) => `${s.name}: ${s.data.length} pts, ${Math.min(...s.data).toFixed(2)}..${Math.max(...s.data).toFixed(2)}`);
      return `[chart "${m.title}" — ${lines.join("; ")}]`;
    }
    return `[${m.kind}]`;
  } catch {
    return "[BAD @@boti JSON] " + line;
  }
}

let failures = 0;
for (const id of readdirSync(lessons).filter((d) => d.includes(filter))) {
  const demoPath = join(lessons, id, "demo.rs");
  if (!existsSync(demoPath)) continue;
  const demo = readFileSync(demoPath, "utf8");
  const target = join(work, "target", id);
  const solPath = join(root, "tools", "solutions", `${id}.rs`);
  const sol = cargo(project(`${id}-solution`, withPrelude(join2(readFileSync(solPath, "utf8"), demo))), target, "run", "9.8\n10.02\nq\n");
  const starter = readFileSync(join(lessons, id, "starter.rs"), "utf8");
  const start = cargo(project(`${id}-starter`, withPrelude(join2(starter, demo))), target, "build");
  if (!start.ok) {
    // some starters fail to compile on purpose (fixing the error IS the task): fine, as long as the demo adds no errors
    // (the demo may hit the same broken items, e.g. a private module in ch07, so it may repeat those error kinds)
    const codes = (out) => new Set(out.match(/^error\[E\d+\]/gm) ?? []);
    const alone = cargo(project(`${id}-starter-alone`, join2(starter, "fn main() {}\n")), target, "build");
    const before = codes(alone.out);
    const extra = [...codes(start.out)].filter((c) => !before.has(c));
    if (!alone.ok && extra.length === 0) {
      start.ok = true;
      console.log(`  (${id}: the starter itself does not compile — intended; the demo adds no new kind of error)`);
    }
  }
  const ok = sol.ok && start.ok;
  if (!ok) failures++;
  console.log(`${ok ? "✓" : "✗"} ${id}: solution+demo ${sol.ok ? "runs" : "FAILS"}, starter+demo ${start.ok ? "compiles" : "DOES NOT COMPILE"}`);
  if (!sol.ok) console.log(sol.out.split("\n").slice(-40).join("\n"));
  else if (!quiet) console.log(sol.stdout.split("\n").map((l) => "    " + boti(l)).join("\n"));
  if (!start.ok) console.log(start.out.split("\n").slice(-40).join("\n"));
}
process.exit(failures ? 1 : 0);
