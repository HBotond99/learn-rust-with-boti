# Task: a telemetry line protocol

Lines look like `$TEMP,23.5,°C*27\r\n`: a `$`, a body of three comma-separated fields (name, value, unit), a `*`, and two hex digits of checksum. The `Reading` struct is given:

```rust
pub struct Reading { pub name: String, pub value: f32, pub unit: String }
```

## 1 · `nmea_checksum(body: &str) -> u8`
XOR of all **bytes** of `body` (the text between `$` and `*`). Empty body → `0`.

## 2 · `format_line(name: &str, value: f32, unit: &str) -> String`
Build `"$<name>,<value with 1 decimal>,<unit>*<checksum as 2 UPPERCASE hex digits>\r\n"`.
Example: `format_line("TEMP", 23.46, "°C")` → `"$TEMP,23.5,°C*27\r\n"`.

## 3 · `parse_line(line: &str) -> Option<Reading>`
Parse a line produced by `format_line` (or by a sensor). Return `None` when:
- it doesn't start with `$`, or has no `*`
- the checksum part isn't exactly 2 hex digits (upper- or lowercase), or doesn't match `nmea_checksum(body)`
- the body doesn't have exactly 3 fields, the name is empty, or the value isn't a number

Trailing whitespace (`\r\n`) must be ignored.

## 4 · `unit_lengths(unit: &str) -> (usize, usize)`
Return `(bytes, chars)`. `"°C"` → `(3, 2)`, `"C"` → `(1, 1)`.

## 5 · `fit_display(text: &str, max_bytes: usize) -> &str`
The longest prefix of `text` that is at most `max_bytes` bytes **and** ends on a character boundary. Never panics. If `text` already fits, return all of it.

```hint
For 1, loop over `body.bytes()` and `^=` into a `u8`. Not `chars()`: a `char` is 4 bytes wide and isn't what goes over the wire.
```

```hint
For 2, two `format!` calls: first the body `format!("{name},{value:.1},{unit}")`, then the frame `format!("${body}*{:02X}\r\n", nmea_checksum(&body))`. A literal `$` needs no escaping in a format string; only `{` and `}` do.
```

```hint
For 3, chain the `Option` steps with `?`:

    let rest = line.trim_end().strip_prefix('$')?;
    let (body, hex) = rest.split_once('*')?;
    if hex.len() != 2 { return None; }
    let cs = u8::from_str_radix(hex, 16).ok()?;

Then `let fields: Vec<&str> = body.split(',').collect();` and check `fields.len()`.
```

```hint
For 5, start at `end = max_bytes.min(text.len())` and step `end` down while `!text.is_char_boundary(end)`. Then return `&text[..end]`.
```
