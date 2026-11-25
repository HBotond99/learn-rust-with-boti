# Patterns are everywhere

A **pattern** describes the *shape* of a value and pulls parts out of it. You've been using them since chapter 3:

```rust
let (raw, gain) = (2048u16, 3);                 // let
fn dist(&(x, y): &(f32, f32)) -> f32 { … }      // function parameters
match msg { Message::Ping => …, _ => … }        // match arms
if let Some(v) = adc.try_read() { … }           // if let
let Some(cfg) = load() else { return; };        // let-else
while let Some(b) = rx_fifo.pop() { … }         // while let
for (i, px) in row.iter().enumerate() { … }     // for
```

```why
A binary protocol decoder in C is a pile of `if (len >= 4 && buf[0] == 0xAA && …)` with manual index arithmetic, and one off-by-one is a buffer over-read. With patterns, the **shape check and the extraction are the same line**, and the compiler checks that you handled every case.
```

```book
[19.1 All the Places Patterns Can Be Used](https://doc.rust-lang.org/book/ch19-01-all-the-places-for-patterns.html) · [19.2 Refutability](https://doc.rust-lang.org/book/ch19-02-refutability.html) · [19.3 Pattern Syntax](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html)
```

---

# Refutable vs irrefutable

- **Irrefutable**: matches every possible value. `let x = 5;`, `let (a, b) = pair;`
- **Refutable**: might fail. `Some(v)`, `0xAA`, `[first, ..]`

| place | needs |
|---|---|
| `let`, function params, `for` | irrefutable |
| `if let`, `while let`, `let … else` | refutable (an irrefutable one gives a warning) |
| `match` arms | refutable, but **all arms together** must cover every value |

```rust
let Some(len) = frame.get(1);
// ❌ error[E0005]: refutable pattern in local binding
//    `None` not covered
//    help: you might want to use `let else`

let Some(&len) = frame.get(1) else { return Err(DecodeError::TooShort) };  // ✅
```

---

# Destructuring structs, enums, tuples, nested

```rust
let Message::Temperature { sensor, centi_c } = msg else { return };   // struct-like variant
let Accel { x, y: tilt_y, .. } = sample;            // rename a field, ignore the rest

match (kind, payload) {                             // match on a tuple of two things
    (0x00, []) => Ok(Message::Ping),
    (0x02, [bpm]) => Ok(Message::HeartRate(*bpm)),
    _ => Err(DecodeError::UnknownKind(kind)),
}

match reading {
    Reading { channel: 0, value: Some(v) } => … ,   // literal + nested enum
    Reading { value: None, .. } => … ,
    Reading { channel, value: Some(v) } => … ,
}
```

- `_` ignores one value; `..` ignores "the rest" (remaining fields, or the middle of a tuple/slice).
- A variable name in a pattern **binds**; a literal or `const` **compares**.

---

# Slice patterns: frames without index arithmetic

Frame format: `[0xAA, len, kind, payload…, checksum]`

```rust
match frame {
    [] => Err(DecodeError::TooShort),
    [sync, ..] if *sync != 0xAA => Err(DecodeError::BadSync(*sync)),
    [0xAA, len, kind, payload @ .., sum] => { /* ≥ 4 bytes guaranteed here */ }
    _ => Err(DecodeError::TooShort),
}
```

- `[a, b, c]` matches exactly 3 elements; `[first, .., last]` matches 2 or more.
- `rest @ ..` binds the middle part as a sub-**slice** `&[u8]`.
- Patterns are checked **top to bottom**: put the specific shapes first.

```eng
This is how a UART/SPI framing layer reads: sync byte, header, variable payload, trailer. The same shape covers NMEA sentences, Modbus RTU (address, function, data, CRC), BLE advertising structures and the frames of most medical sensor modules.
```

---

# Ranges, guards and `@` bindings

```rust
match bpm {
    0 => "asystole",
    1..60 => "bradycardia",          // exclusive range: 1 to 59
    60..=100 => "normal",            // inclusive range
    101.. => "tachycardia",          // open-ended
}
```

**Match guards** add any boolean condition, for things a pattern can't express:

```rust
Message::Accel { x, y, .. } if x.unsigned_abs() > 2000 || y.unsigned_abs() > 2000 => "tilted"
```

**`@` bindings** test a value against a pattern **and** keep it:

```rust
(0x02, &[bpm @ 20..=250]) => Ok(Message::HeartRate(bpm)),   // in range: keep it
(0x02, &[bpm]) => Err(DecodeError::OutOfRange(bpm)),        // otherwise: report it
(kind @ 0x00..=0x03, body) => Err(DecodeError::PayloadSize { kind, len: body.len() }),
```

`|` combines alternatives: `Event::Export | Event::Discard => …`.

---

# `while let` over a byte stream

A serial port delivers a stream with garbage between frames (noise at power-up, a half-received frame). Resync by skipping to the next sync byte:

```rust
let mut rest = bytes;
while let [first, tail @ ..] = rest {
    if *first != 0xAA {
        rest = tail;                     // skip one garbage byte
        continue;
    }
    let Some(&len) = tail.first() else { break };
    let n = len as usize + 4;            // sync + len + kind + payload + checksum
    if rest.len() < n { break; }         // incomplete: wait for more bytes
    out.push(decode(&rest[..n]));
    rest = &rest[n..];
}
```

The loop ends on its own when the pattern stops matching (`rest` is empty). No indices to get wrong.

---

# Exhaustiveness: the compiler's checklist

```rust
pub fn classify_temp(centi_c: i16) -> TempClass {
    match centi_c {
        ..3500 => TempClass::Hypothermia,
        3500..3750 => TempClass::Normal,
        3750..4000 => TempClass::Fever,
        // forgot 4000.. ?
    }
}
// ❌ error[E0004]: non-exhaustive patterns: `4000_i16..=i16::MAX` not covered
```

The compiler checks integer ranges, enum variants, nested patterns and slice lengths, and tells you **exactly** which values are missing. Add a variant to `Message` and every `match` that forgot it becomes a compile error.

For a medical device, that's a safety property: there's no "unhandled message type" path that silently falls through.

---

# Recap

- Patterns appear in `let`, fn params, `match`, `if let`, `let … else`, `while let`, `for`.
- `let`/params/`for` need **irrefutable** patterns; `if let`/`while let`/`let-else` take refutable ones; `match` must be **exhaustive**.
- Destructure structs, enums, tuples and nested values; `_` ignores one value, `..` ignores the rest.
- Slice patterns: `[0xAA, len, kind, payload @ .., sum]`, `[first, .., last]`.
- Ranges `a..b`, `a..=b`, `a..`; guards `if cond`; `name @ pattern` keeps the matched value.

**Task:** decode sensor frames into messages with slice patterns, guards and `@` bindings, resync a noisy byte stream with `while let`, and classify readings with range patterns.
