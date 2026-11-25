# Task: configurable transfer functions

You build the signal chain of a thermistor input: calibration curve → controller error → deadband → gain. Every block is a closure.

## 1 · `make_linear(gain: f32, offset: f32) -> impl Fn(f32) -> f32`
Return a closure computing `gain * x + offset`.

## 2 · `make_deadband(half_width: f32) -> impl Fn(f32) -> f32`
A continuous deadband:
- `|x| <= half_width` → `0.0`
- `x > half_width` → `x - half_width`
- `x < -half_width` → `x + half_width`

## 3 · `compose<F, G>(f: F, g: G) -> impl Fn(f32) -> f32`
Return a closure computing `g(f(x))`: **`f` runs first**, like a signal flowing left to right through a block diagram. `F` and `G` are any `Fn(f32) -> f32`.

## 4 · `make_lookup(points: Vec<(f32, f32)>) -> Box<dyn Fn(f32) -> f32>`
A calibration curve from measured `(x, y)` points, **sorted by increasing `x`**. The closure:
- interpolates linearly between the two neighbouring points,
- returns the first point's `y` for `x` at or below the first `x`, and the last point's `y` at or above the last `x` (no extrapolation),
- returns `0.0` for an empty table.

## 5 · `apply_all<F: FnMut(f32) -> f32>(samples: &[f32], f: F) -> Vec<f32>`
Call `f` on every sample in order and collect the results. Because `f` is `FnMut`, the tests can pass a closure that **counts** something in a captured variable.

## 6 · `make_frame_counter(start: u32) -> impl FnMut() -> u32`
Return a closure that hands out frame sequence numbers: the first call returns `start`, then `start + 1`, … and wraps from `u32::MAX` to `0`. Two counters must be independent.

```hint
For 1, 2, 3 and 6, the returned closure outlives the function, so it must own its captures: start it with `move`.

    pub fn make_linear(gain: f32, offset: f32) -> impl Fn(f32) -> f32 {
        move |x| gain * x + offset
    }
```

```hint
For 4, move `points` into `Box::new(move |x| { … })`. Inside, `points.windows(2)` gives you every pair of neighbours `w[0]`, `w[1]`. Handle the "below the first point" case before the loop and the "above the last" case after it.
```

```hint
For 5, the parameter needs `mut f` so you can call it: calling an `FnMut` mutates the closure's captured state.
```

```hint
For 6, keep the state in a `let mut next = start;` before the closure. Inside: save `next`, advance it with `wrapping_add(1)`, return the saved value. Returning `impl FnMut() -> u32` (not `Fn`) is what allows the mutation.
```
