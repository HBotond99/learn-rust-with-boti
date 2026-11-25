# Task: filters for any sample type

## 1 · `largest<T: PartialOrd + Copy>(samples: &[T]) -> Option<T>`
Return the largest sample, or `None` for an empty slice. It must work for `i32`, `f32` and `u8`.

## 2 · `MovingAverage<T>`
- `MovingAverage::new(size: usize) -> Self`: a window of `size` samples. Panic if `size` is `0`.
- `push(&mut self, sample: T) -> f64`: add the sample and return the mean of the **last `size` samples**. While fewer than `size` samples have arrived, return the mean of the samples so far (no zero padding).

The `impl` block has the bound `T: Copy + Into<f64>`, so it works for `i32` counts and `f32` volts alike. You may change the private fields.

## 3 · `ExpFilter` with a generic method
- `ExpFilter::new(alpha: f64) -> Self`
- `update<T: Into<f64>>(&mut self, x: T) -> f64`: the **first** sample initializes the state to `x`. After that, `state = state + alpha * (x - state)`. Return the new state.
- `value(&self) -> Option<f64>`: `None` before the first sample.

## 4 · `Reading<T>`
- `impl<T> Reading<T>`: `new(value: T, timestamp_ms: u32) -> Self`. No bounds: it must work for any `T`, even arrays.
- `impl<T: Copy + Into<f64>> Reading<T>`: `rate_per_s(&self, later: &Reading<T>) -> f64`, the slope `(later.value − self.value) / Δt` in units per **second**. Return `0.0` if `later.timestamp_ms <= self.timestamp_ms`.
- `impl Reading<f32>`: `to_millivolts(&self) -> Reading<i32>`, volts → millivolts **rounded to the nearest** integer, same timestamp.

The tests plot a noisy pressure step through both of your filters.

```hint
For 1, `samples.first()?` returns early with `None` for an empty slice. Then loop with `for &s in samples` (the `&s` pattern copies each element out, which is allowed because `T: Copy`).
```

```hint
For 2, a ring buffer: keep a `Vec<T>` that grows with `push` until it has `size` elements; after that overwrite `window[next]` and advance `next = (next + 1) % size`. To convert a sample, write the type on the left: `let x: f64 = s.into();`.
```

```hint
For 3, store the state as `Option<f64>`:

    let x: f64 = x.into();
    let y = match self.state {
        None => x,
        Some(s) => s + self.alpha * (x - s),
    };
    self.state = Some(y);
    y
```

```hint
For 4, convert both values with `.into()` before subtracting, and compute Δt as `f64` seconds: `(later.timestamp_ms - self.timestamp_ms) as f64 / 1000.0`. For millivolts: `(self.value * 1000.0).round() as i32`.
```
