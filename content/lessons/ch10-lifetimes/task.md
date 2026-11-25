# Task: zero-copy frame parser

Frame layout: `[0xAA] [len] [payload: len bytes] [checksum]`. The checksum is the **wrapping 8-bit sum of the payload bytes** (`0` for an empty payload). Nothing may be copied: every slice you return must point **into the input buffer** (the tests compare pointers).

## 1 · `parse_frame<'a>(buf: &'a [u8]) -> Result<Frame<'a>, ParseError>`
Parse one frame at the **start** of `buf`. Check in this order:
1. fewer than 2 bytes → `Err(ParseError::TooShort)`
2. `buf[0] != SYNC` → `Err(ParseError::BadSync)`
3. fewer than `2 + len + 1` bytes → `Err(ParseError::Truncated)`
4. checksum byte ≠ sum of the payload → `Err(ParseError::BadChecksum)`

On success: `header = &buf[0..2]`, `payload = &buf[2..2 + len]`, `checksum` = the checksum byte. Bytes after the frame are ignored.

## 2 · `Frame::wire_len(&self) -> usize`
Bytes the frame occupies on the wire: header + payload + 1 checksum byte.

## 3 · `ParseError::describe(&self) -> &'static str`
A short, **different** human-readable message for each variant.

## 4 · `longer_payload<'a>(a: &Frame<'a>, b: &Frame<'a>) -> &'a [u8]`
The longer of the two payloads. On a tie return `a`'s.

## 5 · `FrameReader<'a>`
- `new(buf: &'a [u8]) -> Self`
- `next_frame(&mut self) -> Option<Frame<'a>>`: starting at the current position, try `parse_frame`. On success advance past the frame and return it. On **any** error skip **one** byte (count it in `skipped`) and try again. Return `None` when the buffer is exhausted.
- `skipped(&self) -> usize`: how many garbage bytes have been skipped so far.

## 6 · `longest_valid_run<'a>(samples: &'a [u16], full_scale: u16) -> &'a [u16]`
An ECG front end reports `0` when a lead is off and `full_scale` (or more) when the amplifier saturates. Return the longest contiguous slice of **valid** samples (`0 < s < full_scale`). On a tie return the **first** run. No valid samples → an empty slice.

```hint
For 1, plain indexing and slicing is all you need:

    let len = buf[1] as usize;
    let payload = &buf[2..2 + len];
    let mut sum: u8 = 0;
    for &b in payload {
        sum = sum.wrapping_add(b);
    }
```

```hint
For 5, the frame borrows `self.buf` (lifetime `'a`), not `self`. Copy the slice reference out first: `let rest = &self.buf[self.pos..];`, then `parse_frame(rest)` returns a `Frame<'a>`. Loop `while self.pos < self.buf.len()`.
```

```hint
For 6, track `(start, len)` of the current run and of the best run while you walk the indices. When a run ends (or at the end of the slice) compare with `>` (not `>=`), so ties keep the first run. Return `&samples[best_start..best_start + best_len]`.
```
