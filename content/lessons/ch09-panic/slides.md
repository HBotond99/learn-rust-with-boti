# panic!: stop, something is badly wrong

```rust
fn main() {
    let samples = vec![2048u16, 2051, 2047];
    let i = 7;
    let s = samples[i];          // index out of bounds → panic
    if s > 4095 {
        panic!("12-bit ADC returned {s}");   // or panic explicitly
    }
}
```

```text
thread 'main' panicked at src/main.rs:4:13:
index out of bounds: the len is 3 but the index is 7
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

- A panic **stops the current thread**. On a PC, by default the stack is *unwound* (destructors run), then the program exits.
- `panic = "abort"` in `Cargo.toml` skips unwinding: smaller binary, immediate stop. Firmware always uses abort.
- Panics also come from the standard library: out-of-bounds indexing, integer overflow in debug builds, `unwrap()` on `None`, division by zero.

```book
[9.1 Unrecoverable Errors with panic!](https://doc.rust-lang.org/book/ch09-01-unrecoverable-errors-with-panic.html) · [9.3 To panic! or Not to panic!](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html)
```

---

# Two kinds of failure

| | **bug** (contract violated) | **expected failure** |
|---|---|---|
| example | gain of `NaN` in a calibration constant, empty window passed to `median` | operator typed "75O" instead of "750", sensor NACK, weight out of range |
| who's at fault | the programmer | the world |
| can the caller fix it at run time? | no, the code itself is wrong | yes: retry, ask again, use a default |
| Rust tool | `panic!`, `assert!`, `expect` | `Option` / `Result` (next lesson) |

```why
This split is the core of Rust error handling. A panic says "this program is wrong, continuing would be worse". An `Option`/`Result` says "this can happen, and the type system forces you to decide what to do". Picking the right one makes the code's assumptions explicit.
```

---

# `unwrap` and `expect`

```rust
let raw: Option<u16> = buffer.get(3).copied();

let a = raw.unwrap();                          // panics: "called `Option::unwrap()` on a `None` value"
let b = raw.expect("buffer holds 4 samples");  // panics with YOUR message
```

Both say: *"I'm certain this is `Some` / `Ok`. If not, that's a bug."* Prefer `expect`, and write the message as the **assumption** that was violated:

```rust
let tick_hz = BOARD_CLOCK_HZ
    .checked_div(cfg.prescaler)
    .expect("prescaler must be non-zero (board config)");
```

When the panic happens six months later, the message tells you which assumption broke, not just that something was `None`.

---

# When panicking is the right call (book 9.3)

- **Examples, prototypes, tests.** `unwrap()` is fine while exploring; a failing test *should* panic (that's what `assert!` does).
- **You know more than the compiler.** `"192.168.4.1".parse::<IpAddr>().expect("hard-coded IP is valid")`.
- **Broken invariants / contracts.** Callers passed something the documentation forbids, and continuing would compute garbage silently:

```rust
pub fn median(window: &mut [u16]) -> u16 {
    assert!(!window.is_empty(), "median of an empty window");
    // …
}
```

- **Never for input from outside**: UART bytes, sensor values, a value the nurse typed on the pump keypad. Those are expected failures.

```eng
Assertions are the software version of a mechanical **shear pin**: a deliberate weak point that fails loudly and early, so damage doesn't spread silently through the rest of the system.
```

---

# Validate once, at the boundary

The book's `Guess` example: check the invariant in the **constructor**, and every method after that can rely on it.

```rust
pub struct Calibration {
    gain: f32,
    offset: f32,
}

impl Calibration {
    pub fn new(gain: f32, offset: f32) -> Self {
        assert!(gain.is_finite(), "gain must be finite, got {gain}");
        assert!(gain != 0.0, "gain must be non-zero");
        Calibration { gain, offset }
    }

    pub fn apply(&self, raw: u16) -> f32 {
        raw as f32 * self.gain + self.offset   // no checks needed here
    }
}
```

Calibration constants come from your code or a factory-programmed table. A `NaN` there is a bug, so panicking in `new` is right. A patient's weight is not: it gets an `Option`.

---

# What a panic means on a microcontroller

There's no OS to print a message and return you to a shell. On `no_std`, **you** decide what a panic does by providing exactly one `#[panic_handler]`:

```rust
#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // log over UART / RTT if you can, then:
    loop {}            // halt (debugger can inspect), or trigger a reset
}
```

Usually you pull one in from a crate: `panic-halt` (stop), `panic-reset` (reboot), `panic-probe` (print via the debug probe), or `esp-backtrace` on the ESP32-C3 (prints a backtrace over serial, then halts or resets).

The `-> !` return type means "never returns".

---

# Panic = halt or reset: design for it

A firmware panic is a **stopped device**. For a thermostat that's an annoyance; for an infusion pump it's an alarm and an interrupted therapy.

- **Watchdog timer**: if the main loop stops kicking it (because of a hang or a halted panic), the hardware resets the MCU.
- **Fail-safe outputs**: on reset the GPIO defaults must leave heaters off, motors stopped, valves closed.
- **Panic only for real bugs.** Every `unwrap()` on outside data is a remote-controlled reset button.
- `#[should_panic]` tests let you prove on the PC that the invariant checks **do** fire.

```rust
#[test]
#[should_panic(expected = "gain must be finite")]
fn nan_gain_is_rejected() {
    Calibration::new(f32::NAN, 0.0);
}
```

---

# Recap

- `panic!` stops the thread. Firmware: `panic = "abort"`, and a `#[panic_handler]` that halts, resets or logs.
- `unwrap()` / `expect("assumption")` = "if this fails, it's a bug". Prefer `expect` with a useful message.
- Panic for **broken invariants** (programmer errors), tests and prototypes. Use `Option`/`Result` for **anything from outside**.
- Validate in the constructor, rely on it everywhere else.
- `#[should_panic(expected = "…")]` tests that the guard actually fires.

**Task:** a `Calibration` that panics on invalid constants, a `median` with a non-empty contract, a clock divider using `expect`, and a `checked_dose` that **never** panics on patient input.
