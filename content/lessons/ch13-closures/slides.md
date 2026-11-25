# Closures: functions that remember

A **closure** is an anonymous function that can use variables from the place where it was written.

```rust
let gain = 2.5;
let offset = -0.3;
let to_volts = |raw: f32| gain * raw + offset;   // captures gain and offset

let v = to_volts(1.2);   // 2.7
```

- Parameters go between `| |`. The body is one expression, or a `{ … }` block.
- Types are usually **inferred**: `|raw| gain * raw + offset` works too. After the first call, the types are fixed.
- A plain `fn` can't do this: it only sees its parameters and globals, never the local `gain`.

```why
A sensor needs **configuration plus behaviour**: a gain and an offset from calibration, then "apply them to every sample". A closure packs both into one value you can store, pass around and call. In C you would write a function pointer plus a `void *context` and hope they stay in sync.
```

```book
[13.1 Closures](https://doc.rust-lang.org/book/ch13-01-closures.html)
```

---

# Three ways to capture

The compiler picks the **least powerful** capture the body needs:

```rust
let threshold = 512u16;
let is_high = |s: u16| s > threshold;          // 1. shared borrow &threshold

let mut clipped = 0;
let mut count_clip = |s: u16| if s == 4095 { clipped += 1 };  // 2. mutable borrow &mut clipped
count_clip(4095);
count_clip(100);
// `clipped` is usable again once count_clip is no longer used: clipped == 1

let table = vec![0.0, 0.5, 1.0];
let lookup = move |i: usize| table[i];         // 3. `move`: the closure OWNS table
// println!("{table:?}");  ❌ error[E0382]: borrow of moved value: `table`
```

The borrow rules from chapter 4 still hold. While `count_clip` holds `&mut clipped`, nobody else may read `clipped`.

---

# `move`, step by step

```visual
{
  "type": "bindings",
  "title": "A closure that owns its calibration data",
  "code": "let points = vec![(500.0, 80.0), (1650.0, 25.0)];\nlet curve = move |mv: f32| interpolate(&points, mv);\nlet t = curve(1000.0);\nprintln!(\"{}\", points.len());",
  "steps": [
    { "line": 0, "slots": [{ "name": "points", "type": "Vec<(f32,f32)>", "value": "→ heap [2 points]" }], "note": "The calibration table lives on the heap; `points` owns it." },
    { "line": 1, "slots": [{ "name": "points", "type": "Vec<(f32,f32)>", "value": "moved" }, { "name": "curve", "type": "closure", "value": "owns → heap [2 points]" }], "note": "`move` moves `points` INTO the closure. The closure is now a small struct holding the Vec." },
    { "line": 2, "slots": [{ "name": "points", "type": "Vec<(f32,f32)>", "value": "moved" }, { "name": "curve", "type": "closure", "value": "owns → heap [2 points]" }, { "name": "t", "type": "f32", "value": "56.1" }], "note": "Calling the closure only reads its own data." },
    { "line": 3, "slots": [{ "name": "points", "type": "Vec<(f32,f32)>", "value": "moved", "error": true }, { "name": "curve", "type": "closure", "value": "owns → heap [2 points]" }, { "name": "t", "type": "f32", "value": "56.1" }], "note": "❌ error[E0382]: borrow of moved value: `points`. The data belongs to `curve` now." }
  ]
}
```

You need `move` when the closure must **outlive** the current function (returned, stored, sent to a thread or task).

---

# `Fn`, `FnMut`, `FnOnce`

Every closure automatically implements one or more of these traits, depending on what its body does with the captured values:

| trait | the body… | can be called | example |
|---|---|---|---|
| `Fn` | only reads captures | many times, even shared | a transfer curve `\|x\| k * x` |
| `FnMut` | mutates captures | many times, needs `&mut` | a sample counter |
| `FnOnce` | moves a capture out | **once** | "hand this buffer to DMA" |

Every `Fn` is also `FnMut`, and every `FnMut` is also `FnOnce`. So a function that asks for `FnOnce` accepts *any* closure, and one that asks for `Fn` is the strictest.

```rust
fn apply_all<F: FnMut(f32) -> f32>(samples: &[f32], mut f: F) -> Vec<f32> {
    let mut out = Vec::new();
    for &s in samples { out.push(f(s)); }
    out
}
```

Plain `fn` items implement all three, so `apply_all(&x, f32::abs)` works too.

---

# Returning closures

Every closure has its own unnamed type, so you can't write it down. Two ways to return one:

```rust
// 1. impl Trait: one concrete type, known at compile time. No heap.
fn make_linear(gain: f32, offset: f32) -> impl Fn(f32) -> f32 {
    move |x| gain * x + offset           // `move`: gain/offset die when we return!
}

// 2. Box<dyn Trait>: a heap pointer + vtable. Different closures, one type.
fn make_filter(kind: u8) -> Box<dyn Fn(f32) -> f32> {
    match kind {
        0 => Box::new(|x| x),
        _ => Box::new(move |x| x * kind as f32),
    }
}
```

- `impl Fn` can't return *different* closures from different branches (they are different types).
- `Box<dyn Fn>` can, and it lets you keep a `Vec<Box<dyn Fn(f32) -> f32>>` of mixed transfer functions.

---

# Transfer functions as values

In signal processing you think in **blocks**: linearise → deadband → gain. With closures, each block is a value, and composition is a function:

```rust
fn compose<F, G>(f: F, g: G) -> impl Fn(f32) -> f32
where
    F: Fn(f32) -> f32,
    G: Fn(f32) -> f32,
{
    move |x| g(f(x))        // f first, then g: signal-flow order
}

let chain = compose(make_deadband(0.5), make_linear(4.0, 0.0));
```

A deadband ignores small errors, so the actuator doesn't hunt around the setpoint:

```visual
{ "type": "plot", "title": "make_deadband(0.5): output vs. input", "xLabel": "input (−2 … 2)", "series": [{ "name": "deadband", "data": [-1.5,-1.3,-1.1,-0.9,-0.7,-0.5,-0.3,-0.1,0,0,0,0,0,0.1,0.3,0.5,0.7,0.9,1.1,1.3,1.5] }, { "name": "identity", "data": [-2,-1.8,-1.6,-1.4,-1.2,-1,-0.8,-0.6,-0.4,-0.2,0,0.2,0.4,0.6,0.8,1,1.2,1.4,1.6,1.8,2] }] }
```

```eng
That's a **block diagram in code**. A gain-scheduled controller is the same idea: a table of closures, and the operating point picks which one runs.
```

---

# Closures on a microcontroller

- A closure is a **struct of its captures** plus a function. `impl Fn` closures are monomorphised and usually inlined: **zero cost**, no heap, often no extra instructions at all.
- `Box<dyn Fn>` needs an **allocator** (`alloc` crate, `esp-alloc` on the ESP32-C3) and costs one indirect call. Fine at startup, avoid it in the hot path.
- You already meet closures in embedded APIs:

```rust
// esp-hal / critical-section: run a closure with interrupts masked
critical_section::with(|cs| {
    let mut adc = ADC.borrow_ref_mut(cs);
    /* … */
});

// iterator chains (next lesson) are closures all the way down
let max = samples.iter().copied().fold(0u16, |m, s| m.max(s));
```

```why
In C, "configurable behaviour" means function pointers: an indirect call the compiler can't inline, and a `void *` context with no type checking. Generic closures give you the flexibility *and* the speed of hand-written code.
```

---

# Recap

- `|args| body` creates a closure. It captures variables from its surroundings.
- Capture is by `&`, by `&mut`, or by value with `move`. The borrow rules still apply.
- `Fn` (reads), `FnMut` (mutates), `FnOnce` (consumes). Accept the **loosest** bound you can: `FnMut` for callbacks, `FnOnce` for run-once.
- Return a closure with `impl Fn(..) -> ..` (no heap) or `Box<dyn Fn(..) -> ..>` (mixed types in one collection).
- Returned closures almost always need `move`.

**Task:** build sensor transfer functions as closures (linear, deadband, calibration lookup), compose them, and count clipped samples with an `FnMut` callback.
