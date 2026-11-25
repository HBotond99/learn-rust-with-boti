# A slice is a window into a buffer

A slice borrows a **contiguous part** of an array, a `Vec` or a string, without copying it.

```rust
let ecg: [i16; 1000] = read_adc_block();   // 4 s at 250 Hz
let second_beat: &[i16] = &ecg[250..500];  // samples 250, 251, …, 499
let n = second_beat.len();                 // 250
```

Under the hood a slice is a **fat pointer**: (address of the first element, length). Two machine words; the data stays where it is.

- `&[T]`: a shared slice, read-only.
- `&mut [T]`: a mutable slice, which can change the elements (but not add or remove any).
- `&str`: a slice of a UTF-8 string.

Slices are references, so all the borrowing rules from the last lesson apply.

```book
[4.3 The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
```

---

# Range syntax and bounds

```rust
let frame: [u8; 8] = [0xAA, 0x05, 0x10, 0x20, 0x30, 0x40, 0x50, 0x9C];

&frame[0..2]    // [0xAA, 0x05]   start..end, end excluded
&frame[2..]     // from 2 to the end
&frame[..2]     // from the start to 2 (excluded)
&frame[..]      // the whole thing
&frame[2..=6]   // end included: 5 elements
&frame[6..12]   // ❌ panics at run time: range end index 12 out of range for slice of length 8
frame.get(6..12) // None: the non-panicking version
```

Indexing is **bounds-checked**. An out-of-range slice panics instead of reading whatever happens to be in memory next to your buffer.

```why
Buffer over-reads are what made Heartbleed possible: a length field from the network was trusted, and the code read past the end of the buffer. A Rust slice carries its own length, and every access is checked against it.
```

---

# Take `&[T]`, not `&Vec<T>`

```rust
fn rms(samples: &[f32]) -> f32 {
    let mut sum_sq = 0.0;
    for &s in samples { sum_sq += s * s; }
    (sum_sq / samples.len() as f32).sqrt()
}

let block = [0.1, -0.2, 0.15];        // an array on the stack
let history = vec![0.3; 1000];        // a Vec on the heap
rms(&block);                          // &[f32; 3]  → &[f32]
rms(&history);                        // &Vec<f32>  → &[f32]
rms(&history[900..]);                 // the last 100 samples
```

One function now works on arrays, vectors and parts of either. `&Vec<T>` only accepts whole vectors. Rust converts `&Vec<T>` and `&[T; N]` to `&[T]` automatically (deref coercion).

```eng
Bare-metal firmware often has no heap, so there's no `Vec` at all, only static arrays and `heapless::Vec`. A DSP routine that takes `&[f32]` runs unchanged on the PC (with `Vec`) and on the ESP32-C3 (with a `[f32; 256]` DMA buffer).
```

---

# A slice keeps its buffer borrowed

```visual
{
  "type": "bindings",
  "title": "Header and payload views into one frame",
  "code": "let mut frame = vec![0xAA, 3, 0x10, 0x20, 0x30];\nlet header = &frame[..2];\nlet payload = &frame[2..];\nframe.clear();\nprintln!(\"{header:?} {payload:?}\");",
  "steps": [
    { "line": 0, "slots": [{ "name": "frame", "type": "Vec<u8>", "value": "→ heap [AA, 03, 10, 20, 30]", "mut": true }], "note": "One received serial frame, owned by `frame`." },
    { "line": 1, "slots": [{ "name": "frame", "type": "Vec<u8>", "value": "→ heap [AA, 03, 10, 20, 30]", "mut": true }, { "name": "header", "type": "&[u8]", "value": "→ frame[0], len 2" }], "note": "`header` is (pointer to element 0, length 2). Nothing is copied." },
    { "line": 2, "slots": [{ "name": "frame", "type": "Vec<u8>", "value": "→ heap [AA, 03, 10, 20, 30]", "mut": true }, { "name": "header", "type": "&[u8]", "value": "→ frame[0], len 2" }, { "name": "payload", "type": "&[u8]", "value": "→ frame[2], len 3" }], "note": "Two shared views of the same buffer at once: fine, they're both readers." },
    { "line": 3, "slots": [{ "name": "frame", "type": "Vec<u8>", "value": "→ heap [] ?", "mut": true, "error": true }, { "name": "header", "type": "&[u8]", "value": "→ frame[0], len 2" }, { "name": "payload", "type": "&[u8]", "value": "→ frame[2], len 3" }], "note": "❌ error[E0502]: cannot borrow `frame` as mutable because it is also borrowed as immutable. clear() needs &mut frame, but the slices are still used on the next line." },
    { "line": 4, "slots": [{ "name": "frame", "type": "Vec<u8>", "value": "→ heap [AA, 03, 10, 20, 30]", "mut": true }, { "name": "header", "type": "&[u8]", "value": "→ frame[0], len 2" }, { "name": "payload", "type": "&[u8]", "value": "→ frame[2], len 3" }], "note": "Move clear() below the println! and it compiles. A slice can never show data that has been cleared or reallocated under it." }
  ]
}
```

This is the book's `first_word` lesson: if you stored an *index* instead of a slice, nothing would stop you from clearing the buffer and using a stale index later.

---

# `&str`: string slices

```rust
let line = String::from("SET kp=1.20\r\n");     // owned, from the UART
let cmd: &str = &line[0..3];                    // "SET"
let literal: &str = "STOP";                     // string literals are &str
```

- A string literal is a `&str` pointing into the program's flash/read-only data.
- Write text functions as `fn f(s: &str)`: they accept literals, `String`s (via `&line`) and slices.

```rust
fn command_name(line: &str) -> &str {
    let line = line.trim_start();
    match line.find(' ') {
        Some(i) => &line[..i],     // up to the first space
        None => line,              // a single word
    }
}
```

String indices are **byte** offsets. Slicing in the middle of a multi-byte UTF-8 character (`"µV"`) panics. Serial protocols are usually plain ASCII, where 1 char = 1 byte. Chapter 8 covers the details.

---

# `&mut [T]` and splitting a buffer

```rust
fn remove_dc(block: &mut [f32]) {
    let mean = block.iter().sum::<f32>() / block.len() as f32;
    for x in block.iter_mut() { *x -= mean; }
}

let mut buf = [0.0f32; 512];
remove_dc(&mut buf[256..]);           // only the second half changes

let (first, second) = buf.split_at_mut(256);
process(first);                       // two &mut at once…
dma_refill(second);                   // …legal, because they can't overlap
```

`split_at_mut` hands out two **non-overlapping** mutable slices. Two `&mut buf[..]` taken directly would be E0499; the split proves to the compiler that the halves are disjoint.

```eng
This matches **half-transfer DMA**: one circular buffer, an interrupt when the first half is full (process it while DMA fills the second half), and another when the second half is full. Each half is a `&mut [u16]` with exactly one user at a time.
```

---

# Slice tools for signal processing

```rust
samples.len(); samples.is_empty(); samples.first(); samples.last();
samples.iter().sum::<f32>();
let (head, tail) = frame.split_at(4);          // panics if 4 > len

for w in samples.windows(5) { /* w: &[f32], 5 samples, step 1 */ }
for c in samples.chunks(64) { /* blocks of 64, the last may be shorter */ }
```

`windows(n)` is a **sliding window**: perfect for a moving-average (box-car FIR) filter:

```rust
let mut out = Vec::new();
for w in samples.windows(5) {
    out.push(w.iter().sum::<f32>() / 5.0);
}
```

`n` samples in gives `n − window + 1` outputs. `windows(0)` panics, so guard against a zero window.

```why
Every DSP step (filter, detector, framing) is "look at a part of a buffer". Slices let you do that with zero copies, zero allocations, and bounds checks that the optimizer can often remove.
```

---

# Recap

- `&buf[a..b]` borrows a window; `&[T]`, `&mut [T]` and `&str` are (pointer, length) fat pointers.
- Ranges: `a..b`, `a..`, `..b`, `..`, `a..=b`. Out of bounds panics; `.get(range)` returns `Option`.
- Take `&[T]` / `&str` parameters: they accept arrays, `Vec`s, `String`s and sub-slices.
- A live slice keeps its buffer borrowed, so the buffer can't be cleared or reallocated under it.
- `split_at_mut` gives two disjoint `&mut` halves; `windows` and `chunks` walk a buffer without copying.

**Task:** smooth a signal with a sliding window, return the slice around the first R-peak of an ECG, split a frame into header and payload, extract a serial command name, and remove DC from part of a buffer in place.
