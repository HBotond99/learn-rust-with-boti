# Two string types: `String` and `&str`

```rust
let label: &str = "TEMP";                 // borrowed, fixed, often in flash
let mut line: String = String::new();     // owned, growable, on the heap
line.push('$');
line.push_str(label);
line.push_str(",23.5,C");

let view: &str = &line;                   // borrow a String as &str
let owned: String = label.to_string();    // copy a &str into a new String
```

| | `String` | `&str` |
|---|---|---|
| owns its bytes | yes | no (a view into someone else's) |
| can grow | yes (`push`, `push_str`, `+`, `format!`) | no |
| typical use | building a message | parameters, literals, parsing |

**Write functions that take `&str`.** Both a `String` (via `&s`) and a literal can then be passed in.

```book
[8.2 Storing UTF-8 Encoded Text with Strings](https://doc.rust-lang.org/book/ch08-02-strings.html) · [4.3 The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
```

---

# A string is UTF-8 bytes

A `String` is a `Vec<u8>` that is **guaranteed valid UTF-8**. ASCII characters take 1 byte, others take 2–4.

```rust
let unit = "°C";
assert_eq!(unit.len(), 3);            // BYTES: ° is 0xC2 0xB0, C is 0x43
assert_eq!(unit.chars().count(), 2);  // characters (Unicode scalar values)
assert_eq!(unit.as_bytes(), &[0xC2, 0xB0, 0x43]);
```

```visual
{ "type": "bits", "int": "u8", "value": 194, "title": "0xC2: the first byte of °. Top bits 110 = 'start of a 2-byte character'" }
```

```why
`len()` is what goes over the wire, fills your UART buffer and enters a checksum. `chars().count()` is what a person sees on a display. Mixing them up gives truncated frames and wrong checksums, but only for non-ASCII text, so the bug appears in the field when someone sets the unit to "°C" or "µV".
```

---

# Why `s[0]` doesn't compile

```rust
let unit = String::from("°C");
let c = unit[0];   // ❌ error[E0277]: the type `str` cannot be indexed by `{integer}`
```

What should `unit[0]` return? The byte `0xC2`, which is half a character? The character `°`? Finding the n-th character means scanning from the start, which is O(n), not the O(1) you'd expect from `[]`. Rust refuses to guess.

Say what you mean instead:

```rust
unit.as_bytes()[0]        // 0xC2: a byte
unit.chars().next()       // Some('°'): a character
&unit[0..2]               // "°": a byte range, must land on char boundaries
&unit[0..1]               // panics at run time: byte 1 is inside '°'
unit.is_char_boundary(1)  // false: check before you slice
```

---

# Building text: `format!` and friends

```rust
let name = "TEMP";
let t = 23.456_f32;

let a = format!("{name},{t:.1},°C");          // "TEMP,23.5,°C"
let b = format!("*{:02X}", 0x2Au8);           // "*2A": 2 hex digits, zero padded
let c = format!("{:>6}|", "HR");              // "    HR|": right-aligned, width 6

let mut s = String::from("$");
s += &a;                                      // push_str via +=
```

- `format!` works like `println!` but returns a `String`. It never takes ownership of its arguments.
- `{x:.1}` → 1 decimal, `{x:02X}` → uppercase hex width 2, `{x:>6}` → right-aligned.
- `s1 + &s2` **moves** `s1` and borrows `s2`. For more than two pieces, use `format!`.

On a no-heap MCU: `heapless::String<64>` plus `core::fmt::Write`, so `write!(buf, "{t:.1}")` writes into a fixed buffer.

---

# Parsing text: split, trim, parse

```rust
let line = "$TEMP,23.5,C*55\r\n";

let line = line.trim_end();                      // drop "\r\n"
let rest = line.strip_prefix('$')?;              // Option<&str>
let (body, hex) = rest.split_once('*')?;         // ("TEMP,23.5,C", "55")
let fields: Vec<&str> = body.split(',').collect();
let value: f32 = fields[1].parse().ok()?;        // "23.5" → 23.5
let cs = u8::from_str_radix(hex, 16).ok()?;      // "55" → 0x55
```

- None of these copy: `trim_end`, `strip_prefix`, `split_once`, `split` all return `&str` **views** into the original line.
- `str::parse::<T>()` returns a `Result`. `.ok()` turns it into an `Option` (chapter 9 does this properly).
- `?` on an `Option` inside a function returning `Option` means "return `None` if this is `None`".

---

# A line protocol over UART

Many sensors and GPS modules speak NMEA-style lines:

```text
$TEMP,23.5,°C*27\r\n
 └────body────┘ └┘ checksum: XOR of every byte between '$' and '*', as 2 hex digits
```

```rust
let mut cs = 0u8;
for b in body.bytes() {      // bytes, not chars!
    cs ^= b;
}
```

The checksum covers **bytes**. `°` contributes `0xC2 ^ 0xB0`. A loop over `chars()` would give the wrong result for exactly the non-ASCII units.

```eng
XOR checksums catch any single-bit error and most burst errors on a noisy serial line, for the cost of one instruction per byte. A CRC (chapter 9) is stronger; NMEA 0183, many AT-command modems and hobby telemetry protocols use XOR.
```

---

# Fixed-width fields: truncate on a char boundary

A 16-character LCD, or a fixed 32-byte radio packet, has a **byte** budget. Cutting a string at an arbitrary byte can split a character:

```rust
let msg = "Temp 23.5 °C";       // 13 bytes
// &msg[..11]                   // panics: byte 11 is inside '°'

let mut end = 11.min(msg.len());
while !msg.is_char_boundary(end) {
    end -= 1;                    // back off to the start of that char
}
let fitted = &msg[..end];        // "Temp 23.5 " (10 bytes)
```

Byte `0` and byte `len()` are always boundaries, so the loop always stops.

---

# Recap

- `String` = owned, growable UTF-8; `&str` = a borrowed view. Take `&str` as a parameter.
- `len()` counts **bytes**; `chars().count()` counts characters. `"°C"` is 3 bytes, 2 chars.
- No `s[i]`: say `as_bytes()[i]`, `chars()`, or a byte range on char boundaries.
- `format!("{x:.1}")`, `{:02X}`; parse with `trim_end`, `strip_prefix`, `split_once`, `split`, `parse`.
- Checksums and buffer sizes work on bytes.

**Task:** compute the XOR checksum, parse `$NAME,value,unit*hh` lines (rejecting corrupt ones), format telemetry lines with `°C` correctly, and truncate text to a byte budget without splitting a character.
