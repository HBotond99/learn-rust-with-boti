# Task: windows into sample buffers

## 1 · `moving_average(samples: &[f32], window: usize) -> Vec<f32>`
Box-car filter. Output element `k` is the mean of `samples[k..k + window]`, so there are `len − window + 1` outputs. If `window` is `0` or larger than `samples.len()`, return an empty `Vec`.

## 2 · `beat_window(ecg: &[i16], threshold: i16, half_width: usize) -> &[i16]`
Return the part of `ecg` around the **first R-peak**:
1. Find the first index `i` with `ecg[i] > threshold`. None → return an empty slice.
2. Climb to the peak: while the next sample exists and is **strictly greater** than `ecg[i]`, move `i` forward.
3. Return `ecg[i − half_width ..= i + half_width]`, clipped to the buffer: it never starts before `0` and never ends after the last sample.

The result must be a **slice of `ecg`**, not a copy.

## 3 · `split_header(frame: &[u8], header_len: usize) -> (&[u8], &[u8])`
Split a frame into `(header, payload)`: the first `header_len` bytes and the rest. If the frame is shorter than `header_len`, return the whole frame as the header and an empty payload.

## 4 · `command_name(line: &str) -> &str`
The first word of a serial command line: skip leading whitespace, then take everything up to the next whitespace character (space, tab, `\r`, `\n`) or the end.
- `"  SET kp=1.20\r\n"` → `"SET"`, `"STOP\r\n"` → `"STOP"`, `"   "` → `""`

## 5 · `remove_dc(block: &mut [f32])`
Subtract the block's mean from each of its elements, in place. An empty block is left alone. The test calls it on a **part** of a buffer and checks that the rest is untouched.

```hint
For 1, `samples.windows(window)` yields each window as a `&[f32]`. Sum one with `w.iter().sum::<f32>()`. Check the `window == 0` case first: `windows(0)` panics.
```

```hint
For 2, the end of the window is `(i + half_width + 1).min(ecg.len())` (exclusive), and the start is `i.saturating_sub(half_width)`, which stops at 0 instead of underflowing the `usize`. An empty slice can be written `&ecg[0..0]` or `&[]`.
```

```hint
For 3, `frame.split_at(n)` returns exactly the tuple you need, but panics if `n > frame.len()`. Handle that case first.
```

```hint
For 4, trim the start, then search for the first whitespace character:

    let t = line.trim_start();
    match t.find(char::is_whitespace) {
        Some(i) => &t[..i],
        None => t,
    }

Or the one-liner `line.split_whitespace().next().unwrap_or("")`.
```
