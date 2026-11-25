# Task: decode a wearable sensor's binary protocol

A wearable sends frames over UART:

```text
[0xAA, len, kind, payload (len bytes)…, checksum]
```

| kind | message | payload |
|---|---|---|
| `0x00` | `Ping` | none |
| `0x01` | `Temperature { sensor, centi_c }` | `[sensor, hi, lo]`, `centi_c` is an `i16`, big-endian (3712 = 37.12 °C) |
| `0x02` | `HeartRate(bpm)` | `[bpm]`, valid only for `20..=250` |
| `0x03` | `Accel { x, y, z }` | `[xh, xl, yh, yl, zh, zl]`, three big-endian `i16` |

## 1 · `checksum(bytes: &[u8]) -> u8`
The **wrapping** sum of all bytes (`0xFF + 0x02 = 0x01`). In a frame, the checksum covers `len`, `kind` and the payload: everything between the sync byte and the checksum byte.

## 2 · `decode(frame: &[u8]) -> Result<Message, DecodeError>`
Check in this order and return the **first** error:
1. empty frame → `TooShort`
2. first byte isn't `0xAA` → `BadSync(that byte)`
3. fewer than 4 bytes → `TooShort`
4. payload length ≠ `len` → `BadLength { declared: len, actual: payload length }`
5. checksum mismatch → `BadChecksum { computed, received }`
6. decode by kind (table above):
   - heart rate outside `20..=250` → `OutOfRange(bpm)`
   - a known kind (`0x00..=0x03`) with the wrong payload length → `PayloadSize { kind, len }`
   - any other kind → `UnknownKind(kind)`

## 3 · `decode_stream(bytes: &[u8]) -> Vec<Result<Message, DecodeError>>`
Split a raw byte stream into frames and decode each one:
- skip bytes until a `0xAA`
- a frame starting there is `len + 4` bytes long; if fewer bytes are left (or there is no `len` byte), **stop**: it's an incomplete frame
- otherwise decode exactly those bytes (errors included) and continue after them

## 4 · `classify_temp(centi_c: i16) -> TempClass`
Use range patterns: below 3500 → `Hypothermia`, 3500 up to (not including) 3750 → `Normal`, 3750 up to 4000 → `Fever`, 4000 and above → `Hyperpyrexia`.

## 5 · `describe(msg: &Message) -> String`
| message | text |
|---|---|
| `Ping` | `ping` |
| `Temperature` | `sensor 1: 37.12 °C (Normal)`: 2 decimals, class from `classify_temp` in `{:?}` form |
| `HeartRate` below 60 | `bradycardia: 48 bpm` |
| `HeartRate` 60–100 | `normal: 72 bpm` |
| `HeartRate` above 100 | `tachycardia: 130 bpm` |
| `Accel` with x = y = z = 0 | `free fall` |
| `Accel` with \|x\| > 2000 or \|y\| > 2000 | `tilted: x = 2500, y = 10` |
| any other `Accel` | `level: z = 16384` |

```hint
For 2, one `match frame` does steps 1–3 and pulls out the parts:

    let (len, kind, payload, sum) = match frame {
        [] => return Err(DecodeError::TooShort),
        [sync, ..] if *sync != 0xAA => return Err(DecodeError::BadSync(*sync)),
        [0xAA, len, kind, payload @ .., sum] => (*len, *kind, payload, *sum),
        _ => return Err(DecodeError::TooShort),
    };

The checksum covers `&frame[1..frame.len() - 1]`.
```

```hint
For step 6, match on the tuple `(kind, payload)`. With `&[sensor, hi, lo]` the bytes bind by value, then `i16::from_be_bytes([hi, lo])`. Order the arms: valid shapes first, then `(0x02, &[bpm])` for out-of-range, then `(kind @ 0x00..=0x03, p)` for wrong sizes, then `(kind, _)`.
```

```hint
For 3, `while let [first, tail @ ..] = rest { … }` with `rest = tail;` to skip a byte and `rest = &rest[n..];` after a frame. `let Some(&len) = tail.first() else { break };` gets the length byte.
```

```hint
For 5, `@` keeps the value while testing a range: `Message::HeartRate(bpm @ ..60) => format!("bradycardia: {bpm} bpm")`. Use a literal struct pattern for free fall, `Message::Accel { x: 0, y: 0, z: 0 }`, and a guard for tilted. `i16::unsigned_abs()` avoids the overflow of `abs()` on `i16::MIN`.
```
