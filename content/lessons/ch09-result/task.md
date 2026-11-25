# Task: a sensor pipeline that never crashes

A digital temperature sensor (SHT3x-style) sends 3-byte frames over I²C: `[MSB, LSB, CRC]`. Given in the starter: `BusError`, `SensorError`, a scripted `MockBus` (each `read()` returns the next scripted response and counts `reads`), and a correct `crc8()`.

## 1 · `impl From<BusError> for SensorError`
`BusError::Nack` → `SensorError::Nack`, `BusError::Timeout` → `SensorError::Timeout`.

## 2 · `impl fmt::Display for SensorError`
Exactly these messages:

| variant | message |
|---|---|
| `Nack` | `sensor did not acknowledge (NACK)` |
| `Timeout` | `sensor timed out` |
| `CrcMismatch { expected, got }` | `CRC mismatch: expected 0x92, got 0x0A` (2 uppercase hex digits each) |
| `OutOfRange(t)` | `temperature 130.0 °C out of range` (1 decimal) |
| `BadConfig` | `invalid alarm limit in config` |

## 3 · `is_transient(&self) -> bool`
`true` for `Nack`, `Timeout` and `CrcMismatch` (worth retrying), `false` for the others.

## 4 · `decode(frame: [u8; 3]) -> Result<f32, SensorError>`
1. `expected = crc8(&frame[..2])`. If it differs from `frame[2]` → `Err(CrcMismatch { expected, got: frame[2] })`.
2. `raw = u16::from_be_bytes([frame[0], frame[1]])`, `t = −45 + 175 × raw / 65535` (in `f32`).
3. `t` outside `−40.0..=125.0` → `Err(OutOfRange(t))`. Otherwise `Ok(t)`.

## 5 · `read_temperature(bus: &mut MockBus) -> Result<f32, SensorError>`
Read one frame with `bus.read()?` (your `From` impl converts the error) and decode it. Exactly one bus read per call.

## 6 · `read_with_retry(bus: &mut MockBus, max_attempts: u32) -> Result<f32, SensorError>`
Call `read_temperature` up to `max_attempts` times in total (`0` counts as `1`).
- `Ok` → return it immediately.
- Transient error → try again. If no attempts are left, return this **last** error.
- Non-transient error → return it immediately, without retrying.

## 7 · `parse_alarm_limit(text: &str) -> Result<f32, SensorError>`
Trim whitespace, parse as `f32`. A parse error becomes `BadConfig` (use `map_err` + `?`). A value outside `−40.0..=125.0` → `Err(OutOfRange(value))`.

```hint
For 2, `match self { … }` and `write!(f, "…")` in every arm. Hex formatting: `0x{expected:02X}`. One decimal: `{t:.1}`. Inside a `match self`, the bound fields are references (`&u8`), and that's fine for `write!`.
```

```hint
For 3, `matches!` is a handy macro that turns a pattern into a `bool`:

    matches!(self, SensorError::Nack | SensorError::Timeout | SensorError::CrcMismatch { .. })
```

```hint
For 4, a range check reads well as `if !(-40.0..=125.0).contains(&t) { return Err(SensorError::OutOfRange(t)); }`.
```

```hint
For 6, a `for _ in 0..max_attempts.max(1)` loop with a `match` inside. A **match guard** separates the two error cases:

    Err(e) if e.is_transient() => last = e,
    Err(e) => return Err(e),
```
