# Task: an ADC ring buffer and a decimator

The struct is already declared for you:

```rust
pub struct RingBuffer<const N: usize> {
    buf: [u16; N],
    head: usize, // index of the oldest sample
    len: usize,  // number of valid samples, 0..=N
}
```

You may change the private fields if you prefer another layout. Only the `pub fn`s are tested.

## 1 · `RingBuffer::<N>::new() -> Self`
An empty buffer: all slots `0`, `head = 0`, `len = 0`. Also implement `len(&self) -> usize`, `is_empty(&self) -> bool`, `is_full(&self) -> bool` and `capacity(&self) -> usize` (which is just `N`).

## 2 · `push(&mut self, sample: u16) -> Option<u16>`
Store a new sample.
- Not full → append it after the newest sample, return `None`.
- Full → overwrite the **oldest** sample, advance `head`, and return `Some(overwritten)`.

## 3 · `pop_oldest(&mut self) -> Option<u16>`
Remove and return the oldest sample, or `None` if the buffer is empty.

## 4 · `to_vec(&self) -> Vec<u16>`
All valid samples in order **oldest → newest**, as a new `Vec`. Empty buffer → empty `Vec`.

## 5 · `mean(&self) -> Option<f32>`
The average of the valid samples, or `None` if empty. Sum in a `u32` (16 × 4095 doesn't fit in a `u16`).

## 6 · `decimate(samples: &[u16], factor: usize) -> Vec<u16>`
Downsample by averaging each group of `factor` consecutive samples into one (integer average, rounded down). An incomplete group at the end is dropped. `factor == 0` → empty `Vec`. Create the result with `Vec::with_capacity`, because you know the output length in advance.

Example: `decimate(&[10, 20, 30, 40, 50], 2)` → `[15, 35]`.

```hint
The write index when not full: `(self.head + self.len) % N`. When full, the slot to overwrite is `self.head` itself; afterwards `self.head = (self.head + 1) % N`.
```

```hint
For `to_vec`, walk `i` from `0` to `len` and read `self.buf[(self.head + i) % N]`:

    let mut out = Vec::with_capacity(self.len);
    for i in 0..self.len {
        out.push(self.buf[(self.head + i) % N]);
    }
    out
```

```hint
For `new`, `[0u16; N]` works with a const generic `N`, exactly like `[0u16; 16]`.
```

```hint
For `decimate`, `samples.len() / factor` complete groups. Group `g` covers indices `g * factor .. (g + 1) * factor`. Sum them as `u32`, divide by `factor as u32`, then cast back with `as u16`.
```
