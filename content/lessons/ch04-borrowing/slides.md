# Borrowing: lend it, don't give it away

"Move in, move out" works, but it's clumsy: every function that only *reads* a buffer has to hand it back. A **reference** lets a function use a value without owning it.

```rust
fn mean(samples: &Vec<i16>) -> f32 {        // borrows, doesn't own
    let mut sum: i32 = 0;
    for s in samples { sum += *s as i32; }
    sum as f32 / samples.len() as f32
}

let ecg = vec![120, 135, 980, 110];
let m = mean(&ecg);          // lend it
println!("{:?} mean {m}", ecg); // ✅ still ours
```

- `&ecg` creates a reference: a pointer plus a promise from the compiler that it points to a live value.
- Creating a reference is called **borrowing**. When the function returns, the borrow ends; the owner never changed.
- The parameter type `&Vec<i16>` tells every caller: *this function reads your buffer and gives it back untouched.*

```book
[4.2 References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
```

---

# `&` reads, `&mut` writes

```rust
fn remove_offset(samples: &mut Vec<i16>, offset: i16) {
    for s in samples.iter_mut() {   // each s is a &mut i16
        *s -= offset;               // * = "the value behind the reference"
    }
}

let mut adc = vec![2051, 2049, 2060];   // the owner must be `mut` too
remove_offset(&mut adc, 2048);          // adc == [3, 1, 12]
```

| you write | you get | can read | can modify |
|---|---|---|---|
| `&x` | `&T` shared reference | ✅ | ❌ |
| `&mut x` | `&mut T` mutable reference | ✅ | ✅ |

- `*r` dereferences: it reaches the value behind the reference. Method calls (`samples.len()`) dereference automatically.
- You can only take `&mut x` if `x` itself was declared `let mut`.

```eng
A signature now documents **data flow**, like the arrows on a block diagram: `&Vec` is an input port, `&mut Vec` is an in-out port, an owned `Vec` is material that flows through and doesn't come back.
```

---

# The rule: many readers XOR one writer

At any moment a value can have **either** any number of `&` references **or** exactly one `&mut`, never both.

```visual
{
  "type": "bindings",
  "title": "Readers and writers",
  "code": "let mut buf = vec![10, 20, 30];\nlet r1 = &buf;\nlet r2 = &buf;\nlet w = &mut buf;\nprintln!(\"{r1:?} {r2:?}\");\nlet w = &mut buf;\nw.push(40);",
  "steps": [
    { "line": 0, "slots": [{ "name": "buf", "type": "Vec<i32>", "value": "→ heap [10, 20, 30]", "mut": true }], "note": "The owner." },
    { "line": 1, "slots": [{ "name": "buf", "type": "Vec<i32>", "value": "→ heap [10, 20, 30]", "mut": true }, { "name": "r1", "type": "&Vec<i32>", "value": "→ buf (read)" }], "note": "One shared borrow." },
    { "line": 2, "slots": [{ "name": "buf", "type": "Vec<i32>", "value": "→ heap [10, 20, 30]", "mut": true }, { "name": "r1", "type": "&Vec<i32>", "value": "→ buf (read)" }, { "name": "r2", "type": "&Vec<i32>", "value": "→ buf (read)" }], "note": "Any number of readers is fine: nobody is changing the data." },
    { "line": 3, "slots": [{ "name": "buf", "type": "Vec<i32>", "value": "→ heap [10, 20, 30]", "mut": true }, { "name": "r1", "type": "&Vec<i32>", "value": "→ buf (read)" }, { "name": "r2", "type": "&Vec<i32>", "value": "→ buf (read)" }, { "name": "w", "type": "&mut Vec<i32>", "value": "→ buf (write)", "error": true }], "note": "❌ error[E0502]: cannot borrow `buf` as mutable because it is also borrowed as immutable. r1 and r2 are still used on the next line." },
    { "line": 5, "slots": [{ "name": "buf", "type": "Vec<i32>", "value": "→ heap [10, 20, 30]", "mut": true }, { "name": "w", "type": "&mut Vec<i32>", "value": "→ buf (write)" }], "note": "After their last use (line 5), r1 and r2 are finished. Now a single writer is allowed." },
    { "line": 6, "slots": [{ "name": "buf", "type": "Vec<i32>", "value": "→ heap [10, 20, 30, 40]", "mut": true }, { "name": "w", "type": "&mut Vec<i32>", "value": "→ buf (write)" }], "note": "push may reallocate the heap block. If r1 still existed, it would now point at freed memory. That's exactly what the rule prevents." }
  ]
}
```

Two `&mut` to the same value at once is `error[E0499]`. A borrow lasts until its **last use**, not until the end of the block.

---

# Why the rule: iterator invalidation in one example

```rust
let mut peaks = vec![412, 1033, 1650];
for p in &peaks {              // reading peaks…
    if *p > 1000 {
        peaks.push(*p + 617);  // ❌ E0502: …while modifying it
    }
}
```

In C++ this compiles, and `push` may move the vector to a bigger heap block while the loop still points into the old one. The program reads freed memory, sometimes. Rust refuses to compile it.

The fix is to separate reading and writing in time:

```rust
let mut extra = Vec::new();
for p in &peaks { if *p > 1000 { extra.push(*p + 617); } }
peaks.extend(extra);           // the read borrow has ended
```

---

# No dangling references

A reference can never outlive the value it points to.

```rust
fn latest_frame() -> &Vec<u8> {   // ❌ error[E0106]: missing lifetime specifier
    let frame = vec![0xAA, 0x01, 0x42];
    &frame                        // frame is dropped at `}`…
}                                 // …so this would point at freed memory
```

The fix: return the **owned** value, moving it out to the caller.

```rust
fn latest_frame() -> Vec<u8> {
    vec![0xAA, 0x01, 0x42]
}
```

```why
Returning a pointer to a local buffer is a classic C mistake: `char *fmt() { char buf[32]; …; return buf; }`. It usually *seems* to work, until an interrupt reuses that stack area. In Rust it doesn't compile. Chapter 10 (lifetimes) explains how the compiler tracks this.
```

---

# Who owns the DMA buffer? Rust's answer

A DMA engine writes the ADC samples into RAM **while the CPU keeps running**. In C:

```c
start_dma(adc_buf, 512);
float m = mean(adc_buf, 512);   // races the DMA: half old, half new samples
```

Nothing stops this. In embedded Rust the transfer **takes the buffer** (by value, or as a `&'static mut`) and gives it back only when it's finished:

```rust
// simplified from the esp-hal / embedded-dma style
let transfer = adc_dma.read(buffer);    // buffer MOVED into the transfer
// mean(&buffer);                       // ❌ E0382: buffer was moved
let (adc_dma, buffer) = transfer.wait(); // DMA done: ownership comes back
let m = mean(&buffer);                  // ✅ safe to read now
```

- While the DMA owns the buffer, the CPU can't hold a `&` or a `&mut` to it.
- A *double buffer* (ping-pong) gives the DMA one buffer while the CPU processes the other: two separate `&mut`, to two different values, which is allowed.

```eng
It's a **lockout/tagout** procedure for memory: whoever holds the tag (ownership or the one `&mut`) is the only one who may work on the machine. The compiler checks every tag.
```

---

# Recap

- `&x` borrows for reading, `&mut x` borrows for writing; the owner stays the owner.
- `*r` reaches the value behind a reference; methods auto-dereference.
- **Many readers XOR one writer** (E0502, E0499). A borrow ends at its last use.
- References can't dangle: return owned values from functions that create them.
- This one rule removes iterator invalidation and DMA buffer races at compile time, with zero run-time cost.

**Task:** compute signal statistics through shared borrows, calibrate an ADC buffer in place through `&mut`, remove a baseline (read first, then write), and swap ping-pong DMA buffers.
