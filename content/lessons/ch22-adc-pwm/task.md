# Task: a potentiometer-controlled motor, simulated

## 1 · `raw_to_millivolts(raw: u16, table: &[(u16, u32)]) -> u32`
Convert a raw ADC reading using a calibration table of `(raw, millivolts)` points, sorted by `raw`, with millivolts increasing.
- Between two neighbouring points `(r0, m0)` and `(r1, m1)`: `m0 + (raw − r0) · (m1 − m0) / (r1 − r0)`, in **integer** maths (the division truncates).
- At or below the first point → the first point's millivolts. At or above the last → the last point's millivolts.
- Empty table → `0`.

## 2 · `ledc_max_duty_bits(freq_hz: u32, clk_hz: u32) -> Option<u8>`
The largest duty resolution `bits` in `1..=14` with `freq_hz · 2^bits <= clk_hz`. `None` if not even 1 bit fits, or if `freq_hz == 0`. (`(20_000, 80_000_000)` → `Some(11)`.) Watch out for overflow: `20_000 · 2^14` doesn't fit in a `u32`.

## 3 · `duty_counts(percent: f32, bits: u8) -> u32`
Clamp `percent` to `0..=100` (and treat `NaN` as `0`), then return `percent / 100 · 2^bits`, **rounded** to the nearest count. 100 % is `2^bits`.

## 4 · `Ema`
`Ema::new(alpha)` and `update(x) -> f32`: the **first** call returns `x` unchanged and stores it. Every later call does `y = y + alpha · (x − y)` and returns the new `y`.

## 5 · `PiController`
`PiController::new(kp, ki, out_min, out_max)` starts with a zero integral. `update(setpoint, measured, dt_s) -> f32`:
1. `e = setpoint − measured`, `candidate = integral + e · dt_s`
2. `u = kp · e + ki · candidate`
3. If `u > out_max`: return `out_max`, and keep `candidate` as the new integral **only if `e < 0`** (the error is pulling the output back down). If `u < out_min`: return `out_min`, keep `candidate` only if `e > 0`. Otherwise keep `candidate` and return `u`.

This is *conditional integration*, one common form of anti-windup.

```hint
For 1, `table.first()` and `table.last()` give `Option<&(u16, u32)>`. For the search, `table.windows(2)` yields every neighbouring pair as a slice `w` with `w[0]` and `w[1]`. Do the multiplication in `i64` so `(raw − r0) · (m1 − m0)` can't overflow.
```

```hint
For 2, loop `for bits in 1..=14u8` and keep the last one that fits. Compare in `u64`:

    (freq_hz as u64) << bits <= clk_hz as u64
```

```hint
For 3, `f32::clamp` doesn't remove `NaN`, so check `percent.is_nan()` first. `1u32 << bits` is `2^bits`, and `.round() as u32` finishes it.
```

```hint
For 4, `state: Option<f32>` is `None` until the first sample. A `match self.state { None => x, Some(prev) => … }` covers both cases.
```
