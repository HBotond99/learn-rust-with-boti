# Anatomy of a test

A test is a function marked `#[test]`. It passes if it returns without panicking.

```rust
pub fn adc_to_mv(raw: u16) -> u32 {
    u32::from(raw) * 3300 / 4095
}

#[cfg(test)]              // compiled only for `cargo test`, never into firmware
mod tests {
    use super::*;         // the parent module: private items too

    #[test]
    fn full_scale_is_3300_mv() {
        assert_eq!(adc_to_mv(4095), 3300);
    }
}
```

`cargo test` builds a test binary, runs every `#[test]` function, and prints `ok` / `FAILED` per test. Each test runs in its own thread; a panic in one doesn't stop the others.

```book
[11.1 How to Write Tests](https://doc.rust-lang.org/book/ch11-01-writing-tests.html) · [11.2 Controlling How Tests Are Run](https://doc.rust-lang.org/book/ch11-02-running-tests.html) · [11.3 Test Organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html)
```

---

# Assertions with a message

```rust
assert!(duty <= 100, "duty {duty} % exceeds 100 %");
assert_eq!(crc8(&frame), 0xF4, "CRC of the reference frame");
assert_ne!(state, State::Fault, "pump must not fault on a normal bolus");
```

- `assert_eq!` / `assert_ne!` print **both** values (`left` / `right`) on failure, so the types need `Debug` and `PartialEq`.
- Everything after the condition is a `format!` message. Write what the value **means**, not just what failed.
- **Never** `assert_eq!` two floats. `0.1 + 0.2 != 0.3`. Compare with a tolerance:

```rust
assert!((temp - 25.0).abs() <= 1e-3, "expected 25.0 °C, got {temp}");
```

```why
A failing test is a bug report you wrote in advance. `assertion failed: x == y` sends you to the debugger; `expected 25.0 °C, got -25.0 (sign bit not extended?)` tells you the fix.
```

---

# Expecting panics, returning `Result`

**`#[should_panic]`**: the test passes only if the code panics. Add `expected` to check the message, so an unrelated panic doesn't count as a pass:

```rust
#[test]
#[should_panic(expected = "window size must be at least 1")]
fn zero_window_is_rejected() {
    MovingAverage::<i32>::new(0);
}
```

**`Result` tests**: return `Result<(), E>` and use `?` inside. `Err` = failure.

```rust
#[test]
fn sensor_init_sequence() -> Result<(), I2cError> {
    let mut bus = MockI2c::new();
    configure(&mut bus)?;           // an Err fails the test with its Debug output
    assert_eq!(bus.writes().len(), 1);
    Ok(())
}
```

You can't combine `#[should_panic]` with a `Result` test. To check for an `Err`, use `assert!(r.is_err())` or `assert_eq!(r, Err(…))`.

---

# Running tests

| command | does |
|---|---|
| `cargo test` | all unit, integration and doc tests |
| `cargo test checksum` | only tests whose name contains `checksum` |
| `cargo test -- --test-threads=1` | one at a time (shared files, env vars) |
| `cargo test -- --show-output` | also print `println!` output of passing tests |
| `cargo test -- --ignored` | run only tests marked `#[ignore]` (slow, hardware-in-the-loop) |
| `cargo test --test sensor` | only `tests/sensor.rs` |

Arguments before `--` go to cargo, arguments after it go to the test binary.

```eng
This app runs your code exactly like that: your file becomes `src/lib.rs`, the hidden tests become `tests/check.rs`, and it calls `cargo test -- --test-threads=1`. Your own `#[cfg(test)]` tests run too, **first**. If one of them fails, cargo stops before the hidden tests.
```

---

# Unit tests vs. integration tests

```
my-driver/
├── src/
│   └── lib.rs        ← #[cfg(test)] mod tests { … }   unit tests: see private items
└── tests/
    ├── tmp102.rs     ← integration tests: a separate crate, `use my_driver::*;`
    └── common/
        └── mod.rs    ← shared helpers (mocks, signal generators), not a test file
```

| | unit | integration |
|---|---|---|
| lives in | the same file, `mod tests` | `tests/*.rs` |
| sees | everything (`use super::*`) | only the `pub` API |
| tests | one function, internal invariants | the crate as a user sees it |

Binary crates (`src/main.rs` only) can't have integration tests. That's one reason to keep the logic in `lib.rs` and make `main.rs` thin; chapter 12 does exactly that.

Doc comments are tested too: a ```` ``` ```` block inside `///` is compiled and run by `cargo test`, so examples in docs can't go stale.

---

# Mock hardware: test drivers on the PC

A driver written against a trait (last chapter) doesn't care whether the bus is real:

```rust
pub trait I2c {
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), I2cError>;
    fn write_read(&mut self, addr: u8, bytes: &[u8], buf: &mut [u8]) -> Result<(), I2cError>;
}
```

A **mock** implements the same trait. It records what the driver sent and replays scripted answers:

```rust
let mut bus = MockI2c::new();
bus.queue_read(&[0x19, 0x00]);                       // the "sensor" will answer this
let t = read_temperature_c(&mut bus)?;              // the real driver code
assert_eq!(bus.writes(), &[(0x48, vec![0x00])]);    // it selected the temp register
assert_close(t, 25.0, 1e-6)?;
```

Good mocks **fail loudly**: an unexpected transaction or a wrong length should panic with a clear message instead of returning zeros the driver might happen to accept. And they can **inject faults** (a NACK, a timeout) that are hard to provoke on real hardware.

The crate `embedded-hal-mock` provides ready-made mocks for the embedded-hal traits.

---

# Testing on the target

Some things only the real chip can tell you: timing, interrupts, DMA, the actual sensor. Two crates run `#[test]` functions **on the microcontroller** via a debug probe, with results reported back to `cargo test`:

```rust
// tests/hil.rs with embedded-test (used by esp-hal's own hardware-in-the-loop tests)
#![no_std]
#![no_main]

#[embedded_test::tests]
mod tests {
    #[init]
    fn init() -> esp_hal::peripherals::Peripherals {
        esp_hal::init(esp_hal::Config::default())
    }

    #[test]
    fn tmp102_answers(p: esp_hal::peripherals::Peripherals) {
        /* build a real I²C bus, call the same driver, assert */
    }
}
```

- `defmt-test` is the older equivalent, with `defmt::assert!` and logging over RTT.
- The runner is `probe-rs run --chip esp32c3`, configured in `.cargo/config.toml`.

Strategy: **most** tests on the host (fast, thousands per second, in CI), **a few** hardware-in-the-loop tests for what only silicon can prove.

---

# Recap

- `#[test]` + `assert!` / `assert_eq!` / `assert_ne!` with a message that explains the value.
- `#[should_panic(expected = "…")]` for panics; `-> Result<(), E>` to use `?` in tests.
- Unit tests in `#[cfg(test)] mod tests` (private access); integration tests in `tests/` (public API only).
- Hardware behind a trait → a recording, fault-injecting **mock** → driver tests on the PC.
- On-target tests: embedded-test / defmt-test via probe-rs, for what only the chip can show.

**Task:** this time you build the test tooling: a `MockI2c`, a tolerance helper, a TMP102 temperature driver to test with it, and two unit tests of your own. The hidden tests use **your** mock and **your** helper.
