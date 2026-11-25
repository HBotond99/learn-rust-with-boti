# 🦀 Learn Rust with Boti

A desktop learning app that walks through **The Rust Programming Language** book chapter by chapter, with examples from embedded firmware, control systems, computational imaging and biomedical signal processing. The hardware chapter targets the **ESP32-C3 SuperMini**.

Each concept has:

1. **Slides** with interactive diagrams (overflow explorer, ADC quantization, stack-frame stepper, RAM budget, control loop, thermostat simulator…)
2. **A programming task** in a built-in editor (Monaco). The code is compiled by your real Rust toolchain and checked by hidden tests, and tasks can plot curves or draw images from your results.
3. **Cheat-sheet entries** that unlock when you pass the task.
4. **Personal notes** per concept, which also show up in the cheat sheet.

A progress bar across the top shows how far into the book you are.

## Run it

Requirements: [Rust](https://rustup.rs) (stable) and Node.js 20+.

```powershell
npm install
npm run tauri dev        # desktop app with hot reload
npm run tauri build      # installer in src-tauri/target/release/bundle
```

Progress, notes and code drafts are saved to `%APPDATA%\com.boti.learnrust\state.json`.

## Project layout

```
content/
  course.json                 full outline: chapters 1–22 and their concepts (drives the progress bar)
  lessons/<concept-id>/
    slides.md                 slides separated by a line with only ---
    task.md                   task description (```hint blocks fold away)
    starter.rs                code the learner starts from
    check.rs                  hidden integration tests (use task::*;)
    cheatsheet.json           entries unlocked on completion
src/                          React UI (Vite + TypeScript)
  visuals/                    interactive diagram components
src-tauri/src/runner.rs       writes the task into a cargo project, runs `cargo test`, parses results
tools/solutions/<id>.rs       reference solutions (not shipped to the UI)
tools/verify-lessons.mjs      QA: every solution passes, every starter fails
```

## Writing a lesson

Special fenced blocks in `slides.md` / `task.md`:

| Block | Renders as |
|---|---|
| ` ```rust ` | syntax-highlighted code |
| ` ```visual ` + JSON | an interactive diagram, e.g. `{"type": "bits", "int": "u8", "value": 250}` (see `src/visuals/index.tsx` for all types) |
| ` ```why ` | "Why it matters on a microcontroller" card |
| ` ```eng ` | "Engineering connection" card |
| ` ```book ` | link card to the Rust book section |
| ` ```hint ` | collapsible hint |

Tests can draw results by writing JSON into `$VIZ_OUT/<name>.json`:
`{"kind":"plot", "series":[{"name":"…","data":[…]}], "hlines":[…]}` or
`{"kind":"images", "images":[{"label":"…","width":w,"height":h,"pixels":[0..255]}]}`.

After adding or changing a lesson:

```powershell
node tools/verify-lessons.mjs
```

## Status

- ✅ App shell, slide engine, task runner, cheat sheet, notes, progress
- ✅ Chapter 1 (intro) and Chapter 3 (3 concepts with tasks)
- ⏳ Chapters 2, 4–22: outline only (shown as "soon")
- ⏳ rust-analyzer integration (autocomplete); compiler errors already show inline
- ⏳ Chapter 22: `no_std` builds for `riscv32imc-unknown-none-elf` and flashing via espflash
