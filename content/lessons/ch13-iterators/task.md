# Task: FIR filter, image kernels & signal sources

Try to write every function **without index loops**: `windows`, `zip`, `map`, `sum`, `flat_map` and `collect` are enough.

## 1 · `fir(signal: &[f32], taps: &[f32]) -> Vec<f32>`
For every window `w` of `taps.len()` consecutive samples, output `w[0]*taps[0] + w[1]*taps[1] + …`. The result has `signal.len() - taps.len() + 1` values. Return an **empty** `Vec` if `taps` is empty or longer than `signal`.

## 2 · `rms(signal: &[f32]) -> f32`
Root mean square: `sqrt(mean(x²))`. An empty slice gives `0.0`.

## 3 · `convolve3x3(img: &[u8], width: usize, height: usize, kernel: [[i32; 3]; 3], divisor: i32) -> Vec<u8>`
`img` is grayscale, row-major (`img[y * width + x]`). For every pixel, return

`sum over dy, dx in 0..3 of kernel[dy][dx] * p(x + dx − 1, y + dy − 1)`, divided by `divisor` (integer division), clamped to `0..=255`.

- Outside the image use the **nearest edge pixel** (replicate border), so a flat image stays flat.
- A `divisor` of `0` is treated as `1`.
- The output has the same size as the input.

## 4 · `sobel_magnitude(img: &[u8], width: usize, height: usize) -> Vec<u8>`
Edge strength `|gx| + |gy|`, clamped to `0..=255`, with the same replicate border, where

`gx` uses `[[-1,0,1],[-2,0,2],[-1,0,1]]` and `gy` uses `[[-1,-2,-1],[0,0,0],[1,2,1]]` (no division).

## 5 · `SineSource` — an infinite `Iterator<Item = f32>`
`SineSource::new(freq_hz, sample_rate_hz, amplitude)`. The `n`-th item (starting at `n = 0`) is `amplitude * sin(2π · freq_hz · n / sample_rate_hz)`. It never returns `None`.

## 6 · `Ramp` — a finite `Iterator<Item = u16>`
`Ramp::new(start, stop, step)` yields `start, start + step, start + 2·step, …` as long as the value is `<= stop`. It must not overflow near `u16::MAX`. If `step == 0` or `start > stop`, it yields nothing.

You may change the private fields of both structs.

```hint
For 1, return early if `taps.is_empty()` (`windows(0)` panics). Then:

    signal.windows(taps.len())
        .map(|w| w.iter().zip(taps).map(|(s, t)| s * t).sum())
        .collect()

`windows` on a too-short slice simply yields nothing.
```

```hint
For 3, write a small closure that reads a pixel with clamped coordinates. Use `isize` (or `i64`) for `x + dx − 1` so it can go negative before you clamp:

    let px = |x: isize, y: isize| {
        let x = x.clamp(0, width as isize - 1) as usize;
        let y = y.clamp(0, height as isize - 1) as usize;
        img[y * width + x] as i32
    };

Build the output with `(0..height).flat_map(|y| (0..width).map(move |x| …)).collect()`.
```

```hint
For 4, factor the "weighted 3×3 sum at (x, y)" into a helper function (without division and clamping). Then 3 is `(sum / divisor).clamp(0, 255)` and 4 is `(gx.abs() + gy.abs()).min(255)`.
```

```hint
For 6, store the next value as an `Option<u16>`. In `next()`: take the current value with `self.next?`, then compute the following one with `checked_add` (overflow → `None`) and keep it only if it is `<= stop`. In `new`, start with `None` when `step == 0 || start > stop`.
```
