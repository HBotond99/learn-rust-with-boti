# A trait is a contract

A **trait** lists methods that a type promises to have. It describes *behaviour*, not data.

```rust
pub trait OutputPin {
    fn set_high(&mut self);
    fn set_low(&mut self);
}
```

Any type can sign the contract with an `impl … for …` block:

```rust
pub struct Gpio8;             // the on-board LED of the SuperMini

impl OutputPin for Gpio8 {
    fn set_high(&mut self) { /* write 1 << 8 to GPIO_OUT_W1TS */ }
    fn set_low(&mut self)  { /* write 1 << 8 to GPIO_OUT_W1TC */ }
}
```

The compiler checks that every required method is there, with exactly the declared signature.

```book
[10.2 Traits: Defining Shared Behavior](https://doc.rust-lang.org/book/ch10-02-traits.html)
```

---

# Default methods

A trait can provide a method body that implementers get for free and may override:

```rust
pub trait OutputPin {
    fn set_high(&mut self);
    fn set_low(&mut self);

    fn set_state(&mut self, high: bool) {     // default: built on the required ones
        if high { self.set_high() } else { self.set_low() }
    }
}
```

- Implementers only have to write `set_high` and `set_low`.
- A default method can call the *required* methods, even though it doesn't know the concrete type yet.
- A type that can do better (e.g. one register write for both cases) overrides `set_state` in its `impl`.

```why
Small required core, rich provided API. Every new MCU port writes two methods and gets the whole convenience layer. The `Iterator` trait works the same way: implement `next()`, get `map`, `filter`, `sum` and 70 other methods.
```

---

# Trait bounds: generic code against a contract

Now combine traits with last lesson's generics. The driver doesn't know which chip it runs on, only that the pin and the delay keep their contracts:

```rust
pub trait DelayMs {
    fn delay_ms(&mut self, ms: u32);
}

pub struct Blinker<P: OutputPin, D: DelayMs> {
    pin: P,
    delay: D,
}

impl<P: OutputPin, D: DelayMs> Blinker<P, D> {
    pub fn blink(&mut self, times: u32, on_ms: u32, off_ms: u32) {
        for _ in 0..times {
            self.pin.set_high();
            self.delay.delay_ms(on_ms);
            self.pin.set_low();
            self.delay.delay_ms(off_ms);
        }
    }
}
```

Long bound lists read better in a `where` clause:

```rust
impl<S, R, D> StepperDriver<S, R, D>
where
    S: OutputPin,
    R: OutputPin,
    D: DelayMs,
{ … }
```

---

# `impl Trait` in arguments and return types

**Argument position:** shorthand for an anonymous generic parameter.

```rust
pub fn pulse(pin: &mut impl OutputPin, delay: &mut impl DelayMs, width_ms: u32) {
    pin.set_high();
    delay.delay_ms(width_ms);
    pin.set_low();
}
// same as: fn pulse<P: OutputPin, D: DelayMs>(pin: &mut P, delay: &mut D, width_ms: u32)
```

**Return position:** "I return *some* type that implements the trait, and I won't tell you which."

```rust
pub fn active_low<P: OutputPin>(pin: P) -> impl OutputPin {
    ActiveLow { inner: pin }   // the caller only sees "an OutputPin"
}
```

The concrete type is still fixed at compile time (monomorphized, no heap, no vtable). You can't return *different* types from different branches; that needs `Box<dyn Trait>` (chapter 18).

```eng
An LED wired from VCC through a resistor to the pin lights up when the pin is **low**. `active_low(pin)` hides that wiring detail: the application says `set_high()` = "LED on" and the adapter inverts it. Generic adapters like this are everywhere in embedded Rust.
```

---

# The embedded-hal idea

The real crate [`embedded-hal`](https://docs.rs/embedded-hal) is just a set of traits, with **no code for any chip**:

```rust
// embedded-hal 1.0 (simplified)
pub trait OutputPin: ErrorType {
    fn set_low(&mut self) -> Result<(), Self::Error>;
    fn set_high(&mut self) -> Result<(), Self::Error>;
    fn set_state(&mut self, state: PinState) -> Result<(), Self::Error> { /* default */ }
}
pub trait DelayNs {
    fn delay_ns(&mut self, ns: u32);
    fn delay_ms(&mut self, ms: u32) { /* default: built on delay_ns */ }
}
```

| layer | implements / uses the traits |
|---|---|
| `esp-hal`, `stm32-hal`, `rp-hal`, … | **implement** them for their GPIO, I²C, SPI and timers |
| sensor/actuator driver crates | are **generic** over them: `Bme280<I2C: I2c>` |
| your application | plugs a concrete HAL type into a driver |
| your tests | plug a **mock** in instead |

One BME280 driver crate runs on an ESP32-C3, an STM32 and an RP2040, and on your PC in a test.

---

# Mocks: the same driver, on your PC

A mock pin that **records** what happens, plus a mock delay that advances a fake clock, turns the driver's behaviour into data you can assert on:

```visual
{ "type": "plot", "title": "blink(3, 100, 50) recorded by a mock pin", "xLabel": "time (ms, steps of 10)", "yLabel": "level", "series": [ { "name": "LED pin", "step": true, "data": [1,1,1,1,1,1,1,1,1,1,0,0,0,0,0,1,1,1,1,1,1,1,1,1,1,0,0,0,0,0,1,1,1,1,1,1,1,1,1,1,0,0,0,0,0] } ] }
```

```rust
struct MockPin { log: Vec<bool> }
impl OutputPin for MockPin {
    fn set_high(&mut self) { self.log.push(true); }
    fn set_low(&mut self)  { self.log.push(false); }
}
```

No hardware, no oscilloscope: the waveform is a `Vec`. The hidden tests of this lesson do exactly this.

---

# Rules worth knowing

- **Orphan rule:** you may `impl Trait for Type` only if the trait *or* the type is defined in your crate. You can't implement `std::fmt::Display` for `Vec<u8>`; wrap it in your own struct (the "newtype" pattern).
- Traits must be **in scope** to call their methods: `use embedded_hal::digital::OutputPin;`.
- `#[derive(Debug, Clone, Copy, PartialEq)]` asks the compiler to write standard trait impls for you.
- Blanket impls: `impl<P: OutputPin> OutputPin for ActiveLow<P>` implements the trait for a whole family of types at once.

```why
Traits are how Rust gets polymorphism **without** inheritance or a runtime. With generics the dispatch is resolved at compile time, so an abstract `Blinker<P, D>` compiles down to the same register writes as hand-written C.
```

---

# Recap

- `trait T { fn required(&mut self); fn provided(&self) { … } }`, then `impl T for MyType { … }`.
- Default methods build convenience on a minimal required core.
- Bounds `<P: OutputPin>` / `where` clauses / `impl Trait` arguments: generic code against a contract.
- `-> impl Trait` returns one hidden concrete type, with zero overhead.
- embedded-hal = traits only. HALs implement them, drivers use them, tests mock them.

**Task:** implement `OutputPin` for an LED model, write the default `set_state`, a generic `Blinker` and a `StepperDriver`, and an active-low adapter. The tests plug in recording mock pins and plot your waveforms.
