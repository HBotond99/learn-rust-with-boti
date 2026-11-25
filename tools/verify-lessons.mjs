// Lesson QA: for every lesson with a task, check that
//   1. tools/solutions/<id>.rs passes ALL hidden tests, and
//   2. the starter code does NOT pass (otherwise the task is a no-op).
// Usage:  node tools/verify-lessons.mjs [lesson-id-filter]

import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const lessons = join(root, "content", "lessons");
const work = join(tmpdir(), "learn-rust-with-boti-verify");
const filter = process.argv[2] ?? "";

function cargoTest(dir, target) {
  try {
    const out = execFileSync("cargo", ["test", "--quiet", "--no-fail-fast", "--", "--test-threads=1"], {
      cwd: dir,
      env: { ...process.env, CARGO_TARGET_DIR: target, CARGO_TERM_COLOR: "never" },
      stdio: ["ignore", "pipe", "pipe"],
      encoding: "utf8",
    });
    return { ok: true, out };
  } catch (e) {
    return { ok: false, out: `${e.stdout ?? ""}\n${e.stderr ?? ""}` };
  }
}

function project(name, lib, check) {
  const dir = join(work, name);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(join(dir, "src"), { recursive: true });
  mkdirSync(join(dir, "tests"), { recursive: true });
  writeFileSync(join(dir, "Cargo.toml"), '[package]\nname = "task"\nversion = "0.1.0"\nedition = "2024"\n');
  writeFileSync(join(dir, "src", "lib.rs"), lib);
  writeFileSync(join(dir, "tests", "check.rs"), check);
  return dir;
}

let failures = 0;
for (const id of readdirSync(lessons).filter((d) => d.includes(filter))) {
  const checkPath = join(lessons, id, "check.rs");
  if (!existsSync(checkPath)) continue;
  const check = readFileSync(checkPath, "utf8");
  const solPath = join(root, "tools", "solutions", `${id}.rs`);
  if (!existsSync(solPath)) {
    console.log(`✗ ${id}: missing tools/solutions/${id}.rs`);
    failures++;
    continue;
  }
  // one target dir per lesson: every crate is named `task`, so a shared dir can mix lessons up
  const target = join(work, "target", id);
  const sol = cargoTest(project(`${id}-solution`, readFileSync(solPath, "utf8"), check), target);
  const start = cargoTest(project(`${id}-starter`, readFileSync(join(lessons, id, "starter.rs"), "utf8"), check), target);
  const solOk = sol.ok;
  const starterFails = !start.ok;
  console.log(`${solOk && starterFails ? "✓" : "✗"} ${id}: solution ${solOk ? "passes" : "FAILS"}, starter ${starterFails ? "fails (good)" : "PASSES (task is a no-op!)"}`);
  if (!solOk) console.log(sol.out.split("\n").slice(-40).join("\n"));
  if (!solOk || !starterFails) failures++;
}
process.exit(failures ? 1 : 0);
