# Authoring a lesson

Every concept in `content/course.json` has a folder `content/lessons/<concept-id>/`. Copy the
style of the finished Chapter 3 lessons, especially `ch03-functions-control` (the reference lesson).

## Audience and voice

- The learner is a **mechanical engineer with a biomedical engineering MSc**. They know physics,
  control theory, signals and imaging, and they're new to Rust. Main goal: **embedded Rust** on an
  **ESP32-C3 SuperMini** (RISC-V, 160 MHz, 400 KB SRAM, no FPU). The course still covers *every*
  part of the Rust book, not only the embedded-relevant ones.
- Examples come from **embedded systems, control (PID, filters, state machines), computational
  imaging (pixels, kernels, histograms), biomedical signals (ECG, PPG, infusion pumps) and creative
  engineering**. Don't use generic "foo/bar" or a shopping-cart example.
- Every concept explains **why it helps** (a `why` block), plus an engineering analogy or
  application (an `eng` block) where it fits.
- Plain, direct English. Short sentences. Use **bold** sparingly, for the one thing to remember.
  Don't use marketing words.

## Files

| file | content |
|---|---|
| `slides.md` | 6–9 slides separated by a line containing only `---`. Each starts with a `# Title`. The last slide is `# Recap` and ends with a `**Task:** …` line. |
| `task.md` | `# Task: …`, then numbered `## 1 · \`fn signature\`` sections stating the exact behaviour (edge cases included), then 2–4 `hint` blocks. |
| `starter.rs` | `//! Chapter X.Y — topic` + `//! Press Ctrl+Enter to compile and run the tests.` Then `pub` items with `/// TODO n:` doc comments and `todo!()` bodies. It must **compile** (warnings are fine) and **fail** the tests. |
| `check.rs` | Hidden integration tests: `use task::*;`. Tests are named as readable sentences (`fn heater_keeps_state_inside_band`), and every assert has a helpful message. 5–9 tests. |
| `cheatsheet.json` | 4–7 entries `{ "title", "code", "explain", "embedded" }` (`embedded` may be `""`). These unlock when the concept is completed. |
| `tools/solutions/<id>.rs` | Reference solution. It must pass every test. |

Concepts without a programming task (none planned beyond ch01) would only have `slides.md` and `cheatsheet.json`.

## Hard constraints for tasks

- The learner's file is compiled as `src/lib.rs` of a crate named **`task`**, **edition 2024**,
  **no dependencies**. std only: no `heapless`, `embassy`, `esp-hal` or `rand`. When the real embedded
  crate matters (heapless, embedded-hal, embassy, esp-hal), show it on **slides**, and make the task
  a std-only model of the same idea: a hand-written `RingBuffer<const N>`, a `trait OutputPin` with a
  mock, a tiny executor provided *in check.rs*, and so on.
- Tests run with `cargo test -- --test-threads=1` and a 90 s total timeout. Keep them fast.
- Deterministic only: no time-based assertions and no real randomness (use the `Lcg` from the reference lesson).
- Everything the tests call must be `pub` in the starter, with exactly the signatures the tests use.
  Starter bodies are `todo!()` (or deliberately broken code when the lesson is about a compiler error,
  e.g. a borrow error the learner must fix: the starter may then *fail to compile*, which counts as failing).
- A learner may add `fn main()` to try things out (the ▶ Run button). That's fine and needs no handling.

## Visual output from tests (optional, encouraged)

Tests may write JSON files into the directory in `$VIZ_OUT`; the app shows them under the results.
Copy the `viz()` and `join()` helpers from `ch03-functions-control/check.rs`. Formats:

```json
{"kind":"plot","title":"…","xLabel":"…","yLabel":"…","series":[{"name":"…","data":[1,2,3],"step":false}],"hlines":[{"y":21.5,"label":"off"}]}
{"kind":"images","title":"…","images":[{"label":"input","width":32,"height":32,"pixels":[0,…,255]}]}
```

(`pixels` = grayscale 0–255, row-major. In `data`, `null` is a gap: the line breaks there. The `join()` helper writes NaN as `null`.) Plot your controller's step response, the filtered signal and
the processed image: it makes the result tangible.

## Markdown features in slides / task.md

- Fenced ```` ```rust ```` code is syntax-coloured. Indented code (4 spaces) inside a `hint` is rendered as Rust.
- ```` ```why ```` → "Why this matters" box. ```` ```eng ```` → engineering-connection box.
  ```` ```book ```` → links to the matching Rust book section(s) (`https://doc.rust-lang.org/book/chXX-YY-….html`).
  ```` ```hint ```` → a collapsible hint (task.md only).
- GitHub tables, lists and `inline code` work.
- ```` ```visual ```` with JSON. `type` picks an interactive component:
  - `bits` `{int:"u8"|"i8"|"u16"|"i16", value, title}`: an integer bit-flipper with overflow modes
  - `adc` `{bits, vref}`: ADC quantization demo
  - `bindings` `{title, code, steps:[{line, slots:[{name,type,value,mut?,shadowed?,error?}], note}]}`:
    step-through stack-frame animation. **Great for ownership/borrowing**, because a slot's `value` can be
    text like `"→ heap [1,2,3]"` or `"moved"`, and `error:true` marks it red.
  - `typesizes` `{ramKb, board}`, `controlloop` `{title,setpoint,controller,plant,sensor}`, `thermostat` `{setpoint}`
  - `plot` / `images`: the same JSON as the test viz above (static data)
- **New visual components** are welcome when a concept really benefits from one: a React + TS file in
  `src/visuals/` (see `ControlLoop.tsx` for the style: SVG, class names `chart`, `wire`, `lbl`, the CSS
  variables from `src/App.css`; no new npm dependencies). Don't edit `src/visuals/index.tsx` yourself;
  report the `name: Component` line to register.

## QA (mandatory)

```
node tools/verify-lessons.mjs <concept-id-or-prefix>
```

This must print ✓ for each lesson: the solution passes and the starter fails. Also check that each
`cheatsheet.json` parses (`node -e "JSON.parse(require('fs').readFileSync('<path>','utf8'))"`).
