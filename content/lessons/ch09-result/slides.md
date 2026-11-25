# Result<T, E>: success or a reason why not

```rust
enum Result<T, E> {
    Ok(T),     // the value you wanted
    Err(E),    // why you didn't get it
}
```

`Option<T>` says *"maybe nothing"*. `Result<T, E>` says *"a `T`, or an error `E` explaining what went wrong"*. Like `Option`, it's in the prelude.

```rust
let limit: Result<f32, std::num::ParseFloatError> = "38.5".parse::<f32>();

match limit {
    Ok(t) => println!("alarm at {t} °C"),
    Err(e) => println!("bad config: {e}"),
}
```

```why
In C, `int i2c_read(uint8_t *buf)` returns `-1` and you're free to ignore it. In Rust, the value you want is **inside** the `Result`, so you can't use it without deciding what to do about the error. A forgotten error check becomes a compile error.
```

```book
[9.2 Recoverable Errors with Result](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
```

---

# Your own error type: an enum

A sensor read can fail in several distinct ways, and the caller reacts differently to each:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SensorError {
    Nack,                                  // sensor didn't answer
    Timeout,                               // bus stuck
    CrcMismatch { expected: u8, got: u8 }, // corrupted transfer
    OutOfRange(f32),                       // valid frame, impossible value
    BadConfig,                             // alarm limit didn't parse
}
```

- Variants can carry data, which is useful for logging (`got 0x0A`, `130.0 °C`).
- `#[derive(Debug)]` lets `unwrap()` and `{:?}` print it; `PartialEq` lets tests compare errors.
- The caller can `match` on the variant: retry a NACK, but raise an alarm on `OutOfRange`.

On embedded, error enums are small `Copy` values with no heap: perfect for `no_std`. `embedded-hal` drivers all return `Result<T, Self::Error>`.

---

# The `?` operator

```rust
fn read_temperature(bus: &mut I2c) -> Result<f32, SensorError> {
    let frame = bus.read()?;   // Err → return it right now
    let t = decode(frame)?;    // Ok(v) → unwrap to v and continue
    Ok(t)
}
```

`expr?` means:

```rust
match expr {
    Ok(v) => v,
    Err(e) => return Err(From::from(e)),
}
```

- Only works in a function that returns `Result` (or `Option`, for `?` on `Option`).
- It turns a staircase of `match` blocks into a straight pipeline where every step can fail.
- `main` can return `Result<(), E>` too, so `?` works there.

---

# From: automatic error conversion

The HAL reports a `BusError`, but your driver returns `SensorError`. `?` calls `From::from(e)`, so implement `From` once:

```rust
pub enum BusError { Nack, Timeout }

impl From<BusError> for SensorError {
    fn from(e: BusError) -> SensorError {
        match e {
            BusError::Nack => SensorError::Nack,
            BusError::Timeout => SensorError::Timeout,
        }
    }
}

let frame = bus.read()?;   // BusError → SensorError, automatically
```

```eng
This is the firmware layering from chapter 7 for errors: PAC/HAL errors (`BusError`) get wrapped into driver errors (`SensorError`), which the application may wrap again (`PumpError::Sensor(SensorError)`). Each layer speaks its own vocabulary, and `?` does the translation.
```

---

# map_err: convert one error by hand

When there's no `From` impl, or the conversion needs context, use `map_err`:

```rust
pub fn parse_alarm_limit(text: &str) -> Result<f32, SensorError> {
    let t: f32 = text
        .trim()
        .parse()
        .map_err(|_| SensorError::BadConfig)?;   // ParseFloatError → BadConfig
    if !(-40.0..=125.0).contains(&t) {
        return Err(SensorError::OutOfRange(t));
    }
    Ok(t)
}
```

`|_| SensorError::BadConfig` is a **closure**, a tiny inline function (chapter 13). Here it ignores its argument (`_`) and returns the variant.

Related helpers: `.ok()` (`Result` → `Option`), `.ok_or(err)` (`Option` → `Result`), `.unwrap_or(default)`, `.is_ok()`, `.is_err()`.

---

# Display: errors humans can read

`Debug` is for developers (`CrcMismatch { expected: 146, got: 10 }`). `Display` is for the log, the UI, the service technician:

```rust
use std::fmt;

impl fmt::Display for SensorError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SensorError::Nack => write!(f, "sensor did not acknowledge (NACK)"),
            SensorError::CrcMismatch { expected, got } => {
                write!(f, "CRC mismatch: expected 0x{expected:02X}, got 0x{got:02X}")
            }
            // …
        }
    }
}

println!("read failed: {err}");   // uses Display
let msg = err.to_string();        // Display gives you to_string() for free
```

Implementing `std::error::Error` as well (`impl std::error::Error for SensorError {}`) lets it work with `Box<dyn Error>` (chapter 18). On `no_std`, `core::error::Error` exists too.

---

# Transient vs permanent faults: retry

Not all errors deserve the same reaction. A NACK or a CRC error is often a one-off: EMI from a motor, a sensor still busy converting. A *valid* frame reporting 130 °C won't get better by asking again.

```rust
let mut last = SensorError::Timeout;
for _ in 0..max_attempts {
    match read_temperature(bus) {
        Ok(t) => return Ok(t),
        Err(e) if e.is_transient() => last = e,   // match guard: retry
        Err(e) => return Err(e),                  // permanent: give up now
    }
}
Err(last)
```

```eng
Bounded retry + hold-last-good-value + count the faults is the standard pattern in safety-related sensing: the device keeps running through short glitches, and a persistent fault (counter over a threshold) escalates to an alarm instead of a crash.
```

---

# Recap

- `Result<T, E>`: `Ok(value)` or `Err(reason)`. You can't reach the value without handling the error.
- Custom error = an enum with data; derive `Debug, Clone, Copy, PartialEq`.
- `?` returns early on `Err`, calling `From::from` to convert the error type.
- `map_err(|e| …)` converts errors by hand; `ok()`, `ok_or()` switch between `Option` and `Result`.
- `impl fmt::Display` for messages; `to_string()` comes free.
- Classify faults: retry transient ones a bounded number of times, report permanent ones at once.

**Task:** build a sensor read pipeline (bus → CRC → range check) that returns `Result<f32, SensorError>`, with `From`, `Display`, `?`, `map_err`, and a `read_with_retry` that survives transient faults.
