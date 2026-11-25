# Zero-copy parsing needs references

A UART delivers a byte buffer. A frame inside it looks like this:

| byte | `0` | `1` | `2 … 2+len−1` | `2+len` |
|---|---|---|---|---|
| meaning | sync `0xAA` | `len` | payload | checksum |

You could copy the payload into a new `Vec`. On a microcontroller with 400 KB of RAM and a DMA buffer that already holds the bytes, you'd rather **point into the buffer**: a frame made of slices.

```rust
pub struct Frame<'a> {
    pub header: &'a [u8],
    pub payload: &'a [u8],
    pub checksum: u8,
}
```

The `'a` is a **lifetime parameter**. It says: *a `Frame` must not outlive the buffer its slices point into.*

```book
[10.3 Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
```

---

# The problem lifetimes solve

The borrow checker refuses any reference that could outlive its data. Step through:

```visual
{
  "type": "bindings",
  "title": "A frame that outlives its buffer",
  "code": "let frame;\n{\n    let rx: Vec<u8> = read_uart();\n    frame = parse_frame(&rx).unwrap();\n}\nprintln!(\"{:?}\", frame.payload);",
  "steps": [
    { "line": 0, "slots": [ { "name": "frame", "type": "Frame", "value": "uninitialised" } ], "note": "Declared, not yet set." },
    { "line": 2, "slots": [ { "name": "frame", "type": "Frame", "value": "uninitialised" }, { "name": "rx", "type": "Vec<u8>", "value": "→ heap [AA 03 10 20 30 60]" } ], "note": "The receive buffer lives inside the inner block." },
    { "line": 3, "slots": [ { "name": "frame", "type": "Frame<'rx>", "value": "payload → rx[2..5]" }, { "name": "rx", "type": "Vec<u8>", "value": "→ heap [AA 03 10 20 30 60] (borrowed)" } ], "note": "frame now points INTO rx: no bytes copied." },
    { "line": 4, "slots": [ { "name": "frame", "type": "Frame<'rx>", "value": "payload → freed memory", "error": true }, { "name": "rx", "type": "Vec<u8>", "value": "dropped", "error": true } ], "note": "rx is dropped at the closing brace, but frame still points at it." },
    { "line": 5, "slots": [ { "name": "frame", "type": "Frame<'rx>", "value": "dangling", "error": true } ], "note": "error[E0597]: `rx` does not live long enough. In C this compiles and reads garbage." }
  ]
}
```

Lifetimes don't change how long anything lives. They **describe** relationships, so the compiler can check them.

---

# Annotating functions

When a function returns a reference, the compiler must know **which input** it borrows from:

```rust
fn longer_payload<'a>(a: &Frame<'a>, b: &Frame<'a>) -> &'a [u8] {
    if b.payload.len() > a.payload.len() { b.payload } else { a.payload }
}
```

Read it as: *"for some region `'a`, both frames point into data valid for `'a`, and so does the result."* The result is usable only while **both** sources are alive (the shorter of the two).

- `'a` is declared like a type parameter: `<'a>`. Names are arbitrary; `'a`, `'buf`, `'rx` are common.
- An annotation never makes a reference live longer. It only lets the compiler **reject** code that would use it too long.

```why
In C, `uint8_t *payload(const uint8_t *buf)` gives no hint how long the pointer stays valid; that's in a comment, if anywhere. A Rust signature states it, and the compiler checks every caller. Use-after-free of a DMA buffer becomes a compile error.
```

---

# Elision: why you rarely write `'a`

Most signatures need no annotation, because three **elision rules** fill them in:

1. Each reference parameter gets its own lifetime.
2. If there is **exactly one** input lifetime, it's used for all outputs.
3. If one of the parameters is `&self` or `&mut self`, its lifetime is used for all outputs.

```rust
fn parse_frame(buf: &[u8]) -> Result<Frame, ParseError>          // rule 2 → compiles (with a lint warning)
fn parse_frame(buf: &[u8]) -> Result<Frame<'_>, ParseError>      // clearer: "borrows something"
fn parse_frame<'a>(buf: &'a [u8]) -> Result<Frame<'a>, ParseError> // fully explicit

fn longer(a: &[u8], b: &[u8]) -> &[u8]   // ❌ E0106: missing lifetime specifier
                                          //    two inputs, which one is returned?
```

`'_` is the "elided lifetime" marker. Prefer `Frame<'_>` over a bare `Frame`, so the reader sees that a borrow is involved.

---

# Structs that hold references

```rust
pub struct FrameReader<'a> {
    buf: &'a [u8],     // the whole receive buffer
    pos: usize,
}

impl<'a> FrameReader<'a> {
    pub fn next_frame(&mut self) -> Option<Frame<'a>> { … }
}
```

Look at the return type: `Frame<'a>`, **not** tied to `&mut self`. The frames borrow the *buffer*, not the reader. So you can collect them and drop the reader:

```rust
let rx = uart_dma_buffer();
let frames: Vec<Frame> = {
    let mut r = FrameReader::new(&rx);
    let mut v = Vec::new();
    while let Some(f) = r.next_frame() { v.push(f); }
    v
};  // reader gone, frames still valid: they point into rx
```

With the elided form `fn next_frame(&mut self) -> Option<Frame<'_>>`, rule 3 would tie each frame to the `&mut self` borrow, and you couldn't call `next_frame` again while holding a frame.

---

# `'static`

`'static` means "valid for the whole program run". String literals are `&'static str`: they live in flash/rodata.

```rust
impl ParseError {
    pub fn describe(&self) -> &'static str {
        match self {
            ParseError::BadSync => "first byte is not the 0xAA sync byte",
            …
        }
    }
}
```

- Good for error messages, lookup tables, and `static` buffers.
- A `T: 'static` bound means "`T` holds no short-lived references", required e.g. for data sent to another thread or an Embassy task.
- When the compiler suggests adding `'static` to fix a borrow error, it's usually the wrong fix. Ask which data should live longer.

```eng
On an MCU, `&'static` data costs no RAM: constants and string literals stay in flash. `static mut` DMA buffers given to a peripheral are typed `&'static mut [u8]`, because the hardware may write to them at any time and they must never be freed.
```

---

# Recap

- A lifetime `'a` names a region where a reference is valid. Annotations **relate** lifetimes; they don't extend them.
- Return a reference → the compiler must know which input it comes from. Elision handles one input or `&self`.
- `struct Frame<'a> { payload: &'a [u8] }`: the struct can't outlive the buffer. That's zero-copy, checked.
- Return `Frame<'a>` (not `'_`) from a reader method when the result should borrow the buffer, not the reader.
- `'static` = whole program: literals, flash tables, DMA buffers.

**Task:** parse sync/length/payload/checksum frames into slices of the receive buffer, write a resynchronizing `FrameReader`, compare payloads, and find the longest valid run in an ECG trace, all without copying a byte.
