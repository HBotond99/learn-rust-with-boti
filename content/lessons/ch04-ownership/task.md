# Task: owned buffers and a unique GPIO pin

Every function here **takes ownership** of its input. Some hand it back in the return value.

## 1 · `push_sample(buffer: Vec<u16>, sample: u16, capacity: usize) -> Vec<u16>`
Append `sample` to the end of `buffer` and return the buffer. If it now holds more than `capacity` samples, remove the **oldest** (front) ones until `len == capacity`. With `capacity == 0` the result is always empty.

## 2 · `frame_checksum(frame: Vec<u8>) -> (u8, Vec<u8>)`
Return the XOR of all bytes (`0` for an empty frame) **and** the unchanged frame, so the caller gets ownership back.

## 3 · `split_channels(interleaved: Vec<i16>) -> (Vec<i16>, Vec<i16>)`
A two-lead ECG front end delivers samples interleaved: `[I₀, II₀, I₁, II₁, …]`. Return two new vectors `(lead_i, lead_ii)`: even indices go to `lead_i`, odd indices to `lead_ii`. If the length is odd, the last sample goes to `lead_i`. The input is consumed.

## 4 · `blink(led: OutputPin, times: u32) -> OutputPin`
Toggle the pin `times` times and **give it back**. `OutputPin` is provided at the top of the file: it is not `Copy` and not `Clone`, just like a real pin.

## 5 · `release(led: OutputPin) -> u8`
Return the pin's number. The pin must be **dropped exactly once** (its `Drop` resets it and counts the reset in `PINS_RESET`). The tests check that counter.

```hint
For 1 and 4, the function must change a value it owns, so the parameter needs `mut`:

    pub fn push_sample(mut buffer: Vec<u16>, sample: u16, capacity: usize) -> Vec<u16> {

`buffer.push(x)` appends, `buffer.remove(0)` removes the front element, `buffer.len()` is the length.
```

```hint
For 2, accumulate with a `mut` variable: `for b in &frame { sum ^= *b; }` (iterating over `&frame` borrows it, so `frame` is still yours afterwards). Then return the tuple `(sum, frame)`.
```

```hint
For 3, create two empty vectors with `Vec::new()` and walk the input with an index:

    for (i, s) in interleaved.into_iter().enumerate() {
        if i % 2 == 0 { /* … */ } else { /* … */ }
    }

`into_iter()` consumes the vector and yields owned elements.
```

```hint
For 5, read the number first, then let the pin go out of scope at the end of the function. That's all: the drop happens automatically. Calling `drop(led)` makes it explicit.
```
