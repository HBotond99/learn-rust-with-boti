# The `Iterator` trait

An iterator is anything that can hand out **one item at a time**. The whole trait is one required method:

```rust
pub trait Iterator {
    type Item;                                   // what it yields
    fn next(&mut self) -> Option<Self::Item>;    // Some(item), or None when done
    // … plus ~75 provided methods: map, filter, zip, sum, …
}
```

A `for` loop is just sugar for calling `next()` until it returns `None`:

```rust
let samples = [512u16, 530, 498];
let mut it = samples.iter();
assert_eq!(it.next(), Some(&512));
assert_eq!(it.next(), Some(&530));
assert_eq!(it.next(), Some(&498));
assert_eq!(it.next(), None);
```

```why
Indexing loops (`for i in 0..n { x[i] … }`) are where off-by-one errors and buffer overruns live. Iterators say **what** you do with each sample, and the iterator handles the bounds. In Rust that costs nothing extra (last slide).
```

```book
[13.2 Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html) · [13.3 Improving the I/O project](https://doc.rust-lang.org/book/ch13-03-improving-our-io-project.html) · [13.4 Performance](https://doc.rust-lang.org/book/ch13-04-performance.html)
```

---

# `iter`, `iter_mut`, `into_iter`

| call | yields | the collection afterwards |
|---|---|---|
| `v.iter()` | `&T` | unchanged, still usable |
| `v.iter_mut()` | `&mut T` | modified in place |
| `v.into_iter()` | `T` (owned) | consumed (moved) |

```rust
let mut frame = vec![10u8, 200, 30];
for p in frame.iter_mut() {
    *p = 255 - *p;               // invert the image in place
}
let total: u32 = frame.iter().map(|&p| p as u32).sum();
for p in frame { /* frame is moved: same as frame.into_iter() */ }
```

`for x in &v` means `v.iter()`, `for x in &mut v` means `v.iter_mut()`, and `for x in v` means `v.into_iter()`.

---

# Lazy adapters, consuming methods

**Adapters** (`map`, `filter`, `zip`, `enumerate`, `take`, `skip`, …) build a new iterator and do **no work yet**. **Consumers** (`sum`, `count`, `fold`, `collect`, `max`, `for`) pull the items through.

```rust
let raw = [100u16, 4095, 230, 4095, 180];

raw.iter().map(|&s| s * 2);           // ⚠ warning: unused `Map` that must be used
                                      //   iterators are lazy and do nothing unless consumed

let valid: Vec<u16> = raw.iter()
    .copied()
    .filter(|&s| s != 4095)           // drop saturated readings
    .collect();                       // [100, 230, 180]

let mean = valid.iter().map(|&s| s as f32).sum::<f32>() / valid.len() as f32;
```

Laziness is why `SineSource::new(…)` can be **infinite**: `.take(256)` decides how much is pulled.

---

# The DSP toolbox

| method | does | signal-processing use |
|---|---|---|
| `enumerate()` | `(index, item)` | sample number → time stamp |
| `zip(other)` | pairs two iterators | samples × filter taps |
| `windows(k)` *(slice)* | every overlapping run of `k` | FIR filter, moving average |
| `chunks(k)` *(slice)* | non-overlapping blocks | frames, decimation |
| `map` / `filter` | transform / select | scaling, rejecting outliers |
| `fold(init, f)` | running state → one value | peak-to-peak, min/max |
| `sum()` / `count()` / `max()` | consume to one value | energy, events |
| `rev()`, `step_by(n)`, `skip(n)` | reorder / thin out | decimate by `n` |

```rust
let (lo, hi) = ecg.iter().fold((f32::MAX, f32::MIN), |(lo, hi), &x| (lo.min(x), hi.max(x)));
let peak_to_peak = hi - lo;
```

---

# An FIR filter in one line

A finite-impulse-response filter: each output is a **weighted sum of the last `k` inputs**.

`y[n] = h[0]·x[n] + h[1]·x[n+1] + … + h[k−1]·x[n+k−1]`

```rust
let y: Vec<f32> = x.windows(h.len())                 // every run of k samples
    .map(|w| w.iter().zip(h).map(|(s, t)| s * t).sum())  // dot product with the taps
    .collect();
```

- `windows(k)` on 300 samples gives 300 − k + 1 windows: the "valid" part, no padding.
- `zip` stops at the shorter iterator, so there's no way to read past the taps.
- With all taps `1/k` it's a **moving average**, a low-pass filter.

```eng
Strictly, convolution flips the taps (`h[k−1−i]`). For the **symmetric** taps of a moving average or a linear-phase FIR the flip changes nothing, which is why DSP code usually skips it.
```

---

# 2D convolution: kernels on images

Same idea in two dimensions: slide a 3×3 kernel over the image, multiply, sum, divide, clamp.

| kernel | effect |
|---|---|
| `[[1,1,1],[1,1,1],[1,1,1]] / 9` | box blur (noise reduction) |
| `[[0,-1,0],[-1,5,-1],[0,-1,0]]` | sharpen |
| `[[-1,0,1],[-2,0,2],[-1,0,1]]` | Sobel *x*: vertical edges |

Iterators build the output without a single `push`:

```rust
let out: Vec<u8> = (0..height)
    .flat_map(|y| (0..width).map(move |x| pixel_result(x, y)))  // row-major
    .collect();
```

The inner closure needs **`move`**: it captures `y`, which belongs to the outer closure's call and would otherwise not live long enough.

At the border, a common choice is **replicate**: treat coordinates outside the image as the nearest edge pixel (`x.clamp(0, w-1)`), so a flat image stays flat after blurring.

---

# Your own iterator: a signal source

Implement `next()` and you get the whole toolbox for free:

```rust
pub struct Ramp { next: Option<u16>, stop: u16, step: u16 }

impl Iterator for Ramp {
    type Item = u16;
    fn next(&mut self) -> Option<u16> {
        let current = self.next?;                 // None → we're done
        self.next = current.checked_add(self.step).filter(|&n| n <= self.stop);
        Some(current)
    }
}

// a DAC test ramp, every 256th code, scaled to millivolts
let mv: Vec<u32> = Ramp::new(0, 4095, 256).map(|c| c as u32 * 3300 / 4095).collect();
```

```why
A generator that implements `Iterator` plugs into everything: `zip` it with a recorded signal, `take` a frame, `sum` it, feed it into your FIR filter. A test signal, an ADC driver and a file reader all look the same to downstream code.
```

---

# Zero-cost: the same loop as C

```rust
// iterator version
let e: f32 = x.iter().zip(h).map(|(a, b)| a * b).sum();

// index version
let mut e = 0.0;
for i in 0..h.len().min(x.len()) { e += x[i] * h[i]; }
```

After optimisation (`--release`) both compile to the **same machine code**. The closures are inlined, and the iterator version often needs *fewer* bounds checks, because `zip` already proved the indices are valid. The book measures this with an audio decoder (13.4).

```eng
On the ESP32-C3 there's **no FPU**: every `f32` multiply is a software routine (tens of cycles). Real firmware FIR filters use **fixed-point** taps (`i32`, Q15) with the very same iterator chain. The iterator isn't the cost, the number format is.
```

---

# Recap

- `Iterator` = `type Item` + `fn next(&mut self) -> Option<Item>`. `for` loops call `next()`.
- `iter()` / `iter_mut()` / `into_iter()`: borrow, mutably borrow, or consume.
- Adapters are **lazy**; consumers (`sum`, `collect`, `fold`, `count`) do the work.
- FIR = `windows(k)` + `zip(taps)` + `sum()`. 2D convolution = nested ranges + `flat_map` + clamp.
- Implement `next()` on your type and every adapter works on it. Optimised, it's the hand-written loop.

**Task:** write an FIR filter and an RMS meter, 3×3 image convolution with a Sobel edge detector, and two signal sources that implement `Iterator`.
