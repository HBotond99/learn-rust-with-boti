# Vec<T>: a growable array on the heap

```rust
let mut samples: Vec<u16> = Vec::new();   // empty, no allocation yet
samples.push(2048);
samples.push(2051);

let window = vec![0u16; 64];              // 64 zeros, macro shorthand
```

- An array `[u16; 64]` has its length fixed **at compile time** and lives wherever you put it (stack, static).
- A `Vec<u16>` can grow and shrink **at run time**. Its elements live on the **heap**.
- All elements have the same type `T`. For mixed types, use an enum (chapter 6).

```why
Sample counts often aren't known when you write the code: a recording that lasts as long as the button is held, a log you read back over UART. `Vec` handles "as many as needed" without you managing memory by hand, and it frees the memory automatically when it goes out of scope.
```

```book
[8.1 Storing Lists of Values with Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html)
```

---

# Reading elements: `[i]` vs `.get(i)`

```rust
let v = vec![2048u16, 2051, 2047];

let third: u16 = v[2];              // panics if out of bounds
let maybe: Option<&u16> = v.get(7); // None, no panic

match v.get(7) {
    Some(s) => println!("sample = {s}"),
    None => println!("no sample at index 7"),
}
```

- `v[i]` is for indices you **know** are valid. Out of bounds → panic (chapter 9).
- `v.get(i)` returns `Option<&T>` when the index comes from outside: a command over UART, a user setting.
- `v.pop()` removes the **last** element and returns `Option<T>`; `v.len()`, `v.is_empty()`, `v.first()`, `v.last()`.

A borrow rule shows up here too: while you hold `let first = &v[0];`, you can't `v.push(…)`. A push may **move** the whole buffer (next slide), and `first` would point at freed memory.

---

# Iterating

```rust
let mut v = vec![2048u16, 2051, 2047];

for s in &v {            // read-only: s is &u16
    println!("{s}");
}

for s in &mut v {        // in place: s is &mut u16
    *s -= 2048;          // remove the mid-scale offset
}

for s in v {             // consumes v: s is u16, v is gone afterwards
    println!("{s}");
}
```

`*s` is the **dereference** operator: "the value behind this reference". You need it to change the element itself.

```eng
`for s in &mut v { *s -= offset; }` is a DC-offset removal over a whole capture buffer, in place, without copying a single sample.
```

---

# len, capacity and reallocation

A `Vec` is three words on the stack: **pointer**, **length**, **capacity**. When `len == capacity`, the next `push` allocates a bigger block (usually double), **copies** everything over and frees the old one.

```visual
{ "type": "bindings", "title": "What push does to the heap",
  "code": "let mut v = Vec::with_capacity(2);\nv.push(10);\nv.push(20);\nv.push(30);",
  "steps": [
    { "line": 0, "slots": [{ "name": "v", "type": "Vec<u16>", "value": "len 0, cap 2 → heap [_, _]", "mut": true }], "note": "with_capacity(2) reserves room for two samples up front." },
    { "line": 1, "slots": [{ "name": "v", "type": "Vec<u16>", "value": "len 1, cap 2 → heap [10, _]", "mut": true }], "note": "Fits: just write the value and bump len." },
    { "line": 2, "slots": [{ "name": "v", "type": "Vec<u16>", "value": "len 2, cap 2 → heap [10, 20]", "mut": true }], "note": "Full now. len == capacity." },
    { "line": 3, "slots": [{ "name": "v", "type": "Vec<u16>", "value": "len 3, cap 4 → NEW heap [10, 20, 30, _]", "mut": true }], "note": "No room: allocate 4, copy 10 and 20, free the old block, then write 30. This push took much longer than the others." }
  ] }
```

`Vec::with_capacity(n)` reserves up front, so the first `n` pushes never reallocate.

---

# Why firmware avoids the heap

On the ESP32-C3 you have 400 KB of SRAM and no virtual memory. A heap there brings three problems:

| problem | consequence |
|---|---|
| **Fragmentation** | After hours of alloc/free, there's enough free memory in total but no single block big enough. The device fails after 3 days, not in your test. |
| **Unbounded timing** | A `push` that reallocates copies the whole buffer. Fatal inside a 1 kHz control-loop interrupt. |
| **Out of memory = crash** | No OS to swap to. Allocation failure ends in a panic or reset. |

So most `no_std` firmware has **no allocator at all**: everything is sized at compile time, and worst-case RAM use is known at link time.

```why
Medical devices (IEC 62304) and automotive guidelines (MISRA) often forbid dynamic allocation after start-up for exactly these reasons. Fixed-size buffers make the worst case **provable**.
```

---

# `heapless::Vec`: Vec's API, fixed capacity

The [`heapless`](https://docs.rs/heapless) crate gives you collections whose capacity is a **const generic** parameter:

```rust
use heapless::Vec;

let mut buf: Vec<u16, 32> = Vec::new();   // room for 32, stored inline, no heap

buf.push(2048).unwrap();                  // push returns Result!
if buf.push(4095).is_err() {
    // full: the sample is handed back, nothing is allocated
}
```

- Same methods as `std::vec::Vec`: `push`, `pop`, `get`, `len`, iteration.
- But `push` returns `Result<(), T>`, because "full" is a normal situation you must handle.
- Memory use is `32 × 2 bytes + a length`, known at compile time. It can live in a `static`.

`heapless` also has `String<N>`, `Deque<T, N>` and a lock-free `spsc::Queue` for passing samples from an interrupt to the main loop.

---

# Const generics: `RingBuffer<const N: usize>`

`Vec<u16, 32>` works because a type can take a **number** as a parameter:

```rust
pub struct RingBuffer<const N: usize> {
    buf: [u16; N],     // N is a compile-time constant here
    head: usize,
    len: usize,
}

impl<const N: usize> RingBuffer<N> {
    pub fn capacity(&self) -> usize { N }
}

let adc: RingBuffer<16> = RingBuffer::new();   // 16 samples
let ecg: RingBuffer<500> = RingBuffer::new();  // 2 s at 250 Hz
```

`RingBuffer<16>` and `RingBuffer<500>` are different types, each with exactly the memory it needs. Chapter 10 covers generics in full; here you only need the `<const N: usize>` syntax.

---

# The ring buffer: newest in, oldest out

A ring (circular) buffer keeps the **last N samples**. When it's full, a new sample overwrites the oldest one. No shifting, no allocation, O(1) per sample.

```text
capacity 4, after pushing 1 2 3 4 5 6:

 index:   0   1   2   3
 buf:   [ 5 | 6 | 3 | 4 ]
                  ^ head = oldest
 oldest → newest: 3 4 5 6
```

- Write position = `(head + len) % N`.
- When full: write at `head`, then `head = (head + 1) % N`.

```eng
This is how a scope's pre-trigger buffer works, how a moving-average filter keeps its window, and how a patient monitor shows the "last 10 seconds" of ECG while recording continuously.
```

---

# Recap

- `Vec<T>`: growable, heap-allocated. `push`, `pop`, `v[i]` (panics) vs `v.get(i)` (`Option`), `for x in &v / &mut v / v`.
- A `Vec` is pointer + len + capacity. A push at full capacity reallocates and copies.
- Firmware avoids the heap: fragmentation, unbounded timing, OOM. Use fixed capacity: `heapless::Vec<T, N>` or your own `[T; N]`.
- `struct S<const N: usize>` makes the capacity part of the type.

**Task:** build a fixed-capacity `RingBuffer<const N: usize>` for ADC samples (push with overwrite, oldest→newest readout, mean), plus a `Vec`-based decimation helper.
