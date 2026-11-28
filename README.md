# 🦀 Learn Rust with Boti

<p align="center"><img src="docs/showcase.svg" width="100%" alt="Things you build in the course: tune a PID motor controller with a slider, equalize and edge-detect camera images, lock a camera gimbal onto a target"></p>

A desktop learning app that walks through **The Rust Programming Language** book chapter by chapter, with examples from embedded firmware, control systems, computational imaging and biomedical signal processing. The hardware chapter targets the **ESP32-C3 SuperMini**.

Each concept has:

1. **Slides** with interactive diagrams (overflow explorer, ADC quantization, stack-frame stepper, RAM budget, control loop, thermostat simulator…)
2. **A programming task** in a built-in editor (Monaco). The code is compiled by your real Rust toolchain and checked by hidden tests, and tasks can plot curves or draw images from your results.
3. **Cheat-sheet entries** that unlock when you pass the task.
4. **Personal notes** per concept, which also show up in the cheat sheet.

A progress bar across the top shows how far into the book you are.

## Install (Windows 10/11, 64-bit)

1. **Download the installer.** Open the [latest release](https://github.com/HBotond99/learn-rust-with-boti/releases/latest) and download `Learn-Rust-with-Boti_<version>_x64-setup.exe`. The `.zip` holds the same installer plus a READ ME FIRST.txt.
2. **Run it.** Windows may show *"Windows protected your PC"* because the installer isn't code-signed: click **More info → Run anyway**. No admin rights are needed. It adds a Start-menu entry and an uninstaller (Settings → Apps). Installing over an older version keeps your progress, notes and code.
3. **Install Rust once** (about 10 minutes). The slides work without it, but ▶ Run and ✓ Check solution compile your code with your own Rust toolchain:
   - download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs), pressing Enter to accept the defaults;
   - if it offers the **Visual Studio C++ Build Tools**, say yes (Rust needs them on Windows);
   - back in the app, press **Check again**. The app shows these steps too while Rust is missing.
4. **Optional: smart autocomplete.** When the editor toolbar shows *"basic autocomplete · install smart"*, click it once to install rust-analyzer (1–2 minutes).

Then pick a chapter in the sidebar, read the slides, switch to **Task**, and press **▶ Run → Add a main() to my code** to get the task's interactive tryout.

## Build from source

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
    demo.rs                   example fn main() for the Run button: sliders, charts, images, ✓ checks
src/                          React UI (Vite + TypeScript)
  visuals/                    interactive diagram components
src-tauri/src/runner.rs       writes the task into a cargo project, runs `cargo test`, parses results
tools/solutions/<id>.rs       reference solutions (not shipped to the UI)
src-tauri/src/boti_prelude.rs the boti module (slider, chart, images) appended to every program
tools/verify-lessons.mjs      QA: every solution passes, every starter fails
tools/verify-demos.mjs        QA: every demo.rs runs with its solution and compiles with its starter
docs/showcase.svg             the animated banner at the top of this page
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

In `demo.rs` (the ▶ Run example), a program draws with the `boti` module:
`boti::slider("kp", 0.02, 0.0, 0.1)` returns a slider's value (moving it re-runs the program),
`boti::chart("Speed").line("ω", &v).hline(1000.0, "setpoint").show()` draws a line chart, and
`boti::images("Edges").image("input", w, h, &pixels).show()` shows grayscale images.

After adding or changing a lesson:

```powershell
node tools/verify-lessons.mjs
node tools/verify-demos.mjs
```

## Status

- ✅ App shell, slide engine, task runner, cheat sheet, notes, progress
- ✅ All 22 chapters: 40 concepts with slides, 39 tasks with hidden tests and reference solutions
- ✅ Interactive ▶ Run: live console with input, sliders, charts and images from your own code
- ✅ rust-analyzer autocomplete, hover docs and live errors (one-click install if missing)
- ⏳ Chapter 22 on real hardware: the tasks run on your PC against simulated pins and ADCs; building for
  `riscv32imc-unknown-none-elf` and flashing an ESP32-C3 with espflash is explained in the slides, but not yet a button in the app

## License

Copyright (C) 2026 HBotond99

Learn Rust with Boti is free software: you can redistribute it and/or modify it under the terms of the
[GNU General Public License](LICENSE) as published by the Free Software Foundation, either version 3 of the
License, or (at your option) any later version. It is distributed in the hope that it will be useful, but
WITHOUT ANY WARRANTY; see the [LICENSE](LICENSE) file for details.
