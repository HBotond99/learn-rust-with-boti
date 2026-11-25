# Integers: you choose the width

| Length | Signed | Unsigned | Typical use |
|---|---|---|---|
| 8 bit | `i8` | `u8` | pixels, bytes on a bus |
| 16 bit | `i16` | `u16` | ADC samples, audio |
| 32 bit | `i32` | `u32` | timer ticks, the default `i32` |
| 64 bit | `i64` | `u64` | µs timestamps |
| 128 bit | `i128` | `u128` | rarely |
| pointer size | `isize` | `usize` | indexing, lengths (32 bit on ESP32-C3) |

Rust has **no implicit conversions** between these. A `u16` never silently becomes an `i32`. Click a type below to see how many samples of it fit in your board's RAM:

```visual
{ "type": "typesizes", "ramKb": 400, "board": "ESP32-C3" }
```

```book
[3.2 Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
```

---

# Overflow: what happens at the edge?

A `u8` pixel at **250**, brightened by **+10**. Choose a strategy and press the buttons. Click on bits to flip them.

```visual
{ "type": "bits", "int": "u8", "value": 250, "title": "Integer overflow explorer" }
```

- **plain `+`**: in a **debug** build Rust *panics* (stops with an error). In a **release** build it wraps silently.
- **`wrapping_add`**: wraps around on purpose: 255 + 1 = 0.
- **`checked_add`**: returns `Option`: `Some(v)` or `None` on overflow.
- **`saturating_add`**: clamps at the limit: 250 + 10 = 255.

```why
In C, signed overflow is *undefined behaviour* and unsigned overflow wraps silently. Rust makes you **say which behaviour you want**. A white pixel that wraps to black, or a motor position that jumps from +32767 to −32768, is a real bug. With Rust it becomes either a test failure or an explicit, documented choice.
```

---

# Wrapping on purpose: hardware timers

A free-running 32-bit microsecond counter overflows every 2³² µs ≈ **71.6 minutes**. Elapsed time across the overflow:

```rust
let before: u32 = 4_294_967_290;   // just before the wrap
let now:    u32 = 10;              // just after
let elapsed = now.wrapping_sub(before);   // 16 µs ✅
// now - before  -> panic in debug: "attempt to subtract with overflow"
```

Modular arithmetic gives the right answer *as long as the interval is shorter than one full period*. That's why every embedded time library does exactly this.

```eng
Saturating arithmetic is the integer version of **actuator saturation**: a PWM duty cycle can't exceed 100 %, and a valve can't open more than fully. In control code, `saturating_add` / `clamp` are the right model of the physics.
```

---

# The ADC: from voltage to integer

An ADC turns a voltage into an integer. Drag the resolution: each extra bit **doubles** the number of levels.

```visual
{ "type": "adc", "bits": 4, "vref": 3300 }
```

Converting to millivolts needs `raw × 3300 / 4095`. The **intermediate product** (13.5 million) doesn't fit in a `u16`, so widen first:

```rust
let raw: u16 = 2048;
let mv = u32::from(raw) * 3300 / 4095;    // lossless widening, then integer maths
// let bad = raw * 3300 / 4095;           // u16 overflow → panic in debug
```

Conversions between number types:

| | |
|---|---|
| `u32::from(x)` | **lossless** widening. Only compiles when it can never lose data |
| `u8::try_from(x)` | narrowing that returns `Err` if the value doesn't fit |
| `x as u8` | **truncating** cast: `300u16 as u8 == 44`. Use it deliberately |

---

# Floats, and the ESP32-C3's secret

`f32` (single precision) and `f64` (double). Literals like `2.5` are `f64` unless the type says otherwise.

```rust
let gain: f32 = 0.8;
let v = 3.3_f32 * gain;
```

```why
The **ESP32-C3 has no floating-point unit**. Every `f32` operation is emulated in software and is many times slower than an integer operation (and `f64` is slower still). That's why firmware often uses **fixed-point integers**: millivolts as `u32` instead of volts as `f32`, or hundredths of a degree as `i32`.
The ESP32-S3 has a single-precision FPU, which makes `f32` cheap there but `f64` still expensive. Know your silicon!
```

Floats also have `NaN`, which is not equal to itself. That's why `f32` implements only `PartialEq`/`PartialOrd`, not `Eq`/`Ord`, as you'll see in Chapter 10.

---

# bool, char, tuples, arrays

```rust
let armed: bool = true;
let unit: char = 'µ';               // 4 bytes: any Unicode scalar value

let reading: (u16, u32) = (2048, 1650);    // tuple: group values of different types
let (raw, mv) = reading;                  // destructuring
let mv_again = reading.1;                 // access by index

let window: [u16; 8] = [0; 8];            // array: fixed length, lives on the stack
let first = window[0];
let n = window.len();                     // 8, known at compile time
```

Tuples let a function **return several values**, e.g. `(min, max)` of a buffer.

```why
Arrays have a **fixed size known at compile time**: no heap, no allocation, no fragmentation, which is exactly what a sample buffer on a microcontroller needs. Indexing is bounds-checked: `window[8]` *panics* instead of silently corrupting the variable that happens to live next to it in RAM, the most famous class of C firmware bug.
```

---

# Recap

- Pick the integer width deliberately. Rust never converts between types implicitly.
- Overflow is a bug in debug builds. Choose explicitly: `wrapping_*`, `checked_*`, `saturating_*`.
- Widen before multiplying (`u32::from`). Narrow with `try_from`. Use `as` only when truncation is intended.
- No FPU on the ESP32-C3 → prefer fixed-point integers.
- Tuples group values; arrays are fixed-size, stack-allocated and bounds-checked.

In the **task** you'll convert ADC readings, brighten an image **without wrap-around artefacts**, time across a timer overflow, and average a sample window.
