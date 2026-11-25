# Task: an ADC buffer, borrowed

None of these functions take ownership. Readers get `&Vec<i16>`, writers get `&mut Vec<i16>`. (The next lesson shows that `&[i16]` is even better; here we stick with `Vec`.)

## 1 · `min_max(samples: &Vec<i16>) -> (i16, i16)`
The smallest and largest sample, as `(min, max)`. Empty buffer → `(0, 0)`.

## 2 · `mean(samples: &Vec<i16>) -> f32`
The arithmetic mean. Empty buffer → `0.0`. Watch out: 1000 samples of `30_000` don't fit in an `i16` sum. Accumulate in a wider type.

## 3 · `calibrate(samples: &mut Vec<i16>, offset: i16, gain: f32)`
Correct every sample **in place**: `new = round((old − offset) × gain)`, saturated to the `i16` range (`−32768..=32767`).

## 4 · `remove_baseline(samples: &mut Vec<i16>)`
Subtract the mean (from your `mean`, rounded to the nearest integer) from every sample, so the signal is centred on zero. Empty buffer → nothing happens.

## 5 · `swap_buffers(ready: &mut Vec<i16>, filling: &mut Vec<i16>)`
Ping-pong DMA buffers. The DMA has just filled `filling`. Afterwards:
- `ready` holds the freshly filled samples (for the CPU to process),
- `filling` holds the **old** `ready` buffer, **emptied** (`len() == 0`), so the DMA can refill it.

Don't copy the samples: swap the two vectors.

```hint
For 1, start with `let mut lo = samples[0];` (after handling the empty case with an early `return`) and walk the rest with `for &s in samples { … }`. The `&s` pattern copies each `i16` out of its reference.
```

```hint
For 2 and 3, `as` converts between number types: `s as i32`, `s as f32`. Converting a float to an integer with `as` **saturates**: `40000.0_f32 as i16` is `32767`, and `-1e9 as i16` is `-32768`. That's exactly the saturation task 3 wants.
```

```hint
For 3, you need a mutable reference to each element:

    for s in samples.iter_mut() {
        *s = /* computed from *s */;
    }
```

```hint
For 4, call `mean(samples)` first. You hold a `&mut Vec<i16>`, and Rust lets you pass it where a `&Vec<i16>` is expected: it lends a shared view for the duration of the call. Then loop and subtract. The read is finished before the writes begin, so the borrow checker is happy.
```

```hint
For 5, `std::mem::swap(a, b)` exchanges the values behind two `&mut` references. Then `.clear()` the buffer that goes back to the DMA.
```
