# Variables are immutable by default

```rust
let gain = 4;     // a *binding*: the name `gain` is bound to the value 4
gain = 5;         // ❌ error[E0384]: cannot assign twice to immutable variable
```

In C, every variable can be changed unless you write `const`. **Rust is the other way round**: a value can only change if you *ask* for it with `mut`.

Why make that the default?

- When you read code, a plain `let` tells you *"this never changes"*. Nobody (not an interrupt, not another function) will modify it behind your back.
- The compiler can optimise more aggressively.
- Most values in good code, like calibration factors, configuration and intermediate results, are computed once and never change.

```why
In firmware, accidental writes are a classic bug: a calibration constant overwritten by a stray assignment, or a configuration struct changed in an ISR. Immutable-by-default makes every mutation **visible and intentional**.
```

```book
[3.1 Variables and Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)
```

---

# Watch the stack frame

Step through the code. Each `let` creates a new slot on the stack. Orange slots are `mut`.

```visual
{
  "type": "bindings",
  "title": "let, mut and shadowing",
  "code": "let x = 5;\nx = 6;\nlet mut count = 0;\ncount += 1;\nlet t = 2650;\nlet t = t - 500;\nlet t = t / 100;",
  "steps": [
    { "line": 0, "slots": [{ "name": "x", "type": "i32", "value": "5" }], "note": "An immutable binding. `x` is 5 for the rest of its scope." },
    { "line": 1, "slots": [{ "name": "x", "type": "i32", "value": "5", "error": true }], "note": "❌ error[E0384]: cannot assign twice to immutable variable `x`. The compiler stops you." },
    { "line": 2, "slots": [{ "name": "x", "type": "i32", "value": "5" }, { "name": "count", "type": "i32", "value": "0", "mut": true }], "note": "`let mut` opts in to mutation." },
    { "line": 3, "slots": [{ "name": "x", "type": "i32", "value": "5" }, { "name": "count", "type": "i32", "value": "1", "mut": true }], "note": "The same slot is modified in place." },
    { "line": 4, "slots": [{ "name": "x", "type": "i32", "value": "5" }, { "name": "count", "type": "i32", "value": "1", "mut": true }, { "name": "t", "type": "i32", "value": "2650" }], "note": "Raw sensor value, in hundredths of a degree." },
    { "line": 5, "slots": [{ "name": "x", "type": "i32", "value": "5" }, { "name": "count", "type": "i32", "value": "1", "mut": true }, { "name": "t", "type": "i32", "value": "2650", "shadowed": true }, { "name": "t", "type": "i32", "value": "2150" }], "note": "Shadowing: a NEW `t` is created from the old one. The old one is hidden, not modified." },
    { "line": 6, "slots": [{ "name": "x", "type": "i32", "value": "5" }, { "name": "count", "type": "i32", "value": "1", "mut": true }, { "name": "t", "type": "i32", "value": "2650", "shadowed": true }, { "name": "t", "type": "i32", "value": "2150", "shadowed": true }, { "name": "t", "type": "i32", "value": "21" }], "note": "Each step of the conversion gets a fresh, immutable `t`." }
  ]
}
```

---

# `mut`: when a value really must change

```rust
let mut position_um = 0;          // a stepper motor's position
for _ in 0..200 {                 // 200 steps
    position_um += 25;            // 25 µm per step
}
// position_um == 5000
```

Counters, accumulators, state that evolves over time: use `mut` for these. If you write `mut` and never change the value, the compiler **warns** you that it is unnecessary.

```eng
Think of `mut` as a flag on a drawing: "this dimension is adjustable". Everything else is a fixed dimension. A reader scanning the code immediately sees which quantities evolve, like the integrator state of a controller or a sample counter.
```

---

# Constants: values known at compile time

```rust
const TIMER_FREQ_HZ: u32 = 16_000_000;              // 16 MHz
const TICKS_PER_MS: u32 = TIMER_FREQ_HZ / 1_000;    // computed by the compiler
const ADC_CHANNELS: usize = 4;
```

- `const` needs an explicit **type**.
- The convention is **UPPER_SNAKE_CASE**.
- The value must be computable **at compile time**. It may use other constants and arithmetic.
- `_` in numbers is only for readability: `16_000_000 == 16000000`.

```why
A `const` does not use RAM. The compiler pastes the value wherever it is used, and it ends up in flash as part of the instructions. Deriving constants from each other (`TICKS_PER_MS` from `TIMER_FREQ_HZ`) means changing the clock is a **one-line change**, and the compiler checks the arithmetic, including overflow.
```

There is also `static`: a value with a **fixed address in memory**. You will need it for DMA buffers and memory-mapped registers in later chapters.

---

# Shadowing: a pipeline of conversions

Sensor data passes through stages: raw → offset-corrected → scaled. Shadowing lets you reuse the name **without** making anything mutable:

```rust
let t = read_sensor();   // 2650  (hundredths of °C, includes self-heating)
let t = t - 500;         // 2150  (offset removed)
let t = t / 100;         // 21    (whole degrees)
```

Shadowing vs. `mut`:

| | `let mut x` | shadowing `let x = …x…` |
|---|---|---|
| changes the existing value | ✅ | ❌, creates a new variable |
| can change the **type** | ❌ | ✅ e.g. `let v = v as f32;` |
| value is immutable afterwards | ❌ | ✅ |

```rust
let samples = "4096";                 // &str from a serial command
let samples: u32 = samples.parse().unwrap();   // same name, now a number
```

---

# Recap

- `let` → immutable. `let mut` → mutable, which is a deliberate and visible decision.
- `const NAME: Type = expr;` → a compile-time value in flash. Derive constants from each other.
- Shadowing → a new variable with the same name. It's great for conversion pipelines and can change the type.

Now open the **task**. You'll configure a timer, fix a stepper-motor function the compiler rejects, and clean up a temperature conversion with shadowing.
