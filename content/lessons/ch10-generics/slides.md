# One function, many sample types

Your sensors don't agree on a type. The ADC gives `i32` counts (or `u16`), the IMU driver gives `f32` volts, an 8-bit camera gives `u8` pixels. Without generics you write the same peak finder three times:

```rust
fn largest_i32(s: &[i32]) -> Option<i32> { /* … */ }
fn largest_f32(s: &[f32]) -> Option<f32> { /* … the same lines again … */ }
fn largest_u8 (s: &[u8])  -> Option<u8>  { /* … and again */ }
```

With a **type parameter** `T` you write it once:

```rust
fn largest<T: PartialOrd + Copy>(samples: &[T]) -> Option<T> {
    let mut max = *samples.first()?;
    for &s in samples {
        if s > max { max = s; }
    }
    Some(max)
}
```

`<T>` after the name declares the parameter. You can then use `T` like any other type in the signature and the body.

```book
[10 Generic Types, Traits, and Lifetimes](https://doc.rust-lang.org/book/ch10-00-generics.html) · [10.1 Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
```

---

# Trait bounds: what may `T` do?

Inside `largest`, the compiler only lets you do with `T` what you **promised** in the signature. Without bounds:

```rust
fn largest<T>(samples: &[T]) -> Option<T> {
    let mut max = samples[0];   // ❌ E0508: cannot move out of a slice (T might not be Copy)
    if samples[1] > max {}      // ❌ E0369: binary operation `>` cannot be applied to type `T`
    …
}
```

So you add **trait bounds** after a colon:

| bound | means | lets you |
|---|---|---|
| `T: PartialOrd` | values can be compared | use `<`, `>` |
| `T: Copy` | a plain bitwise copy is fine | read `samples[i]` out by value |
| `T: Into<f64>` | `T` converts losslessly to `f64` | `let x: f64 = s.into();` |

`i32`, `u16`, `u8` and `f32` all implement these three. **Traits are the next lesson.** For now read a bound as "`T` must support this operation".

```why
The bound is the contract, checked when you write the generic code, not when someone uses it. A C++ template error shows up deep inside the template at the call site. A Rust generic that compiles is valid for **every** `T` that meets the bounds.
```

---

# Generic structs and enums

A timestamped measurement, for any value type:

```rust
pub struct Reading<T> {
    pub value: T,
    pub timestamp_ms: u32,
}

let temp  = Reading { value: 21.5_f32, timestamp_ms: 1000 };  // Reading<f32>
let count = Reading { value: 2048_i32, timestamp_ms: 1000 };  // Reading<i32>
let gps   = Reading { value: (47.5, 19.0), timestamp_ms: 9 }; // Reading<(f64, f64)>
```

You've been using generic **enums** since chapter 6:

```rust
enum Option<T>    { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }
```

Several parameters are fine: `struct Calibrated<Raw, Eng> { raw: Raw, eng: Eng }`. But if you need more than two or three, the design probably wants splitting.

---

# Generic `impl` blocks

```rust
impl<T> Reading<T> {                       // for EVERY T: no bounds needed
    pub fn new(value: T, timestamp_ms: u32) -> Self {
        Reading { value, timestamp_ms }
    }
}

impl<T: Copy + Into<f64>> Reading<T> {     // only for numeric T
    pub fn as_f64(&self) -> f64 { self.value.into() }
}

impl Reading<f32> {                        // only for f32: a concrete impl
    pub fn to_millivolts(&self) -> Reading<i32> { /* … */ }
}
```

- `impl<T>` declares `T` for the block. The bounds can differ per block, so methods appear only where they make sense.
- A **method** can have its own type parameter too, even on a non-generic struct:

```rust
impl ExpFilter {
    pub fn update<T: Into<f64>>(&mut self, x: T) -> f64 { /* … */ }
}
```

```eng
`Reading<f32>::to_millivolts()` is a units boundary: volts as floats on the PC side, integer millivolts on an MCU **without an FPU** (the ESP32-C3 emulates every float operation in software).
```

---

# Monomorphization: generics cost nothing at run time

The compiler copies a generic function **once per concrete type you use**, and optimizes each copy as if you had written it by hand:

```rust
largest(&adc_counts);   // compiles largest::<i32>
largest(&volts);        // compiles largest::<f32>
largest(&pixels);       // compiles largest::<u8>
```

There's no boxing, no type tag and no runtime dispatch. `largest::<u8>` is exactly as fast as `largest_u8`.

The price is **code size**: three copies in flash.

| | run time | flash |
|---|---|---|
| generic `fn f<T>` | fastest, inlinable | one copy per `T` used |
| trait object `&dyn Trait` (ch18) | an indirect call | one copy |

```eng
The ESP32-C3 SuperMini has 4 MB of flash, so a few copies of a filter don't matter. On a 32 KB part they might. Tools such as `cargo bloat` show what takes space; `opt-level = "s"` in `Cargo.toml` and keeping big generic functions thin (a generic wrapper around a non-generic core) are the usual remedies.
```

---

# A generic moving-average filter

```rust
pub struct MovingAverage<T> {
    window: Vec<T>,
    size: usize,
    next: usize,
}

impl<T: Copy + Into<f64>> MovingAverage<T> {
    pub fn push(&mut self, sample: T) -> f64 {
        // store the sample in a ring buffer, return the mean of the window
        …
        let mut sum = 0.0;
        for &s in &self.window {
            let x: f64 = s.into();   // the bound makes this legal
            sum += x;
        }
        sum / self.window.len() as f64
    }
}
```

The output is `f64`, whatever the input type. The mean of `i32` counts is usually not an integer, and `Into<f64>` is lossless for `i32`, `u16`, `u8` and `f32` (but not for `i64`, which is why `i64` doesn't implement it).

An **exponential filter** (first-order IIR low-pass) needs no buffer at all:

y[n] = y[n−1] + α·(x[n] − y[n−1])

Small α = heavy smoothing, slow response. It's the discrete RC low-pass.

---

# Recap

- `fn f<T: Bound>(x: T)`, `struct S<T>`, `enum E<T>`, `impl<T> S<T>`: write the logic once, use it for every type.
- **Bounds** say what `T` can do (`PartialOrd`, `Copy`, `Into<f64>`). The compiler checks the generic code against them.
- Different `impl` blocks can have different bounds; `impl Reading<f32>` adds methods for one concrete type only.
- **Monomorphization**: zero run-time cost, one copy per type in flash.

**Task:** write a generic peak finder, a moving-average filter and an exponential filter that work with both `i32` ADC counts and `f32` volts, and a timestamped `Reading<T>`.
