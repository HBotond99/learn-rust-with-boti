# Task: build the test bench

This time **you** write the test tooling. The hidden tests use your `MockI2c` and your `assert_close` to test your driver, and they also check the mock and the helper themselves. The `I2c` trait and `I2cError` are given.

## 1 · `MockI2c` (implements `I2c`)
- `new() -> Self`: no writes recorded, no reads queued.
- `queue_read(&mut self, bytes: &[u8])`: script one answer for a later `write_read`. Answers are used **first in, first out**.
- `fail_next(&mut self)`: the **next** transaction (either method) returns `Err(I2cError::Nack)`, records nothing and consumes no queued answer. Only one transaction fails.
- `writes(&self) -> &[(u8, Vec<u8>)]`: every write so far as `(address, bytes)`, in order. The write half of a `write_read` is recorded too.
- `pending_reads(&self) -> usize`: queued answers not used yet.
- `write_read`: record the write, then take the oldest queued answer:
  - none left → `Err(I2cError::NoResponseQueued)`
  - its length differs from `buffer.len()` → **panic** with a message that contains `MockI2c` and both lengths
  - otherwise copy it into `buffer`, `Ok(())`.

## 2 · TMP102 driver (address `TMP102_ADDR = 0x48`)
- `read_temperature_c(i2c: &mut impl I2c) -> Result<f32, I2cError>`: one `write_read` to `0x48` with the pointer byte `[0x00]` and a **2-byte** buffer. The temperature is the top 12 bits of the big-endian 16-bit word, **signed** (two's complement), times `0.0625 °C`. Example: `[0x19, 0x00]` → 25.0, `[0xE7, 0x00]` → −25.0.
- `enter_shutdown(i2c: &mut impl I2c) -> Result<(), I2cError>`: one `write` to `0x48` of `[0x01, 0x61, 0xA0]` (config register, shutdown bit set).
- Errors from the bus are passed on with `?`.

## 3 · `assert_close(actual: f32, expected: f32, tol: f32) -> Result<(), String>`
`Ok(())` if `|actual − expected| <= tol`. Otherwise `Err` with a message that contains **both** values (formatted with `{}`). A `NaN` must give `Err`.

## 4 · your own unit tests
At the bottom of the file are two tests marked `#[ignore]` with `todo!()` bodies. Remove the `#[ignore]` and write them. They run before the hidden tests.

```hint
For 1, a `std::collections::VecDeque<Vec<u8>>` is a FIFO: `push_back` to queue, `pop_front` to take. Store the NACK request as a `bool` and check it at the start of both methods:

    if self.nack_next {
        self.nack_next = false;
        return Err(I2cError::Nack);
    }
```

```hint
For 2, `i16::from_be_bytes([buf[0], buf[1]]) >> 4` sign-extends: `>>` on a signed integer is an *arithmetic* shift. Then `raw as f32 * 0.0625`.
```

```hint
For 3, write the condition so that NaN fails. `(actual - expected).abs() <= tol` is `false` for NaN, while `(actual - expected).abs() > tol` would also be `false`, letting NaN pass!
```

```hint
For 4, a `Result` test lets you use `?` with your helper. `map_err` turns the `I2cError` into a `String` with a small closure (chapter 13):

    #[test]
    fn decodes_negative_temperature() -> Result<(), String> {
        let mut bus = MockI2c::new();
        bus.queue_read(&[0xE7, 0x00]);
        let t = read_temperature_c(&mut bus).map_err(|e| format!("{e:?}"))?;
        assert_close(t, -25.0, 1e-6)
    }
```
