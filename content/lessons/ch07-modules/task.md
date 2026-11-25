# Task: layer the status-LED firmware

The starter is one `lib.rs` with four layers: `pac`, `hal::gpio`, `drivers::led` and `app`. **It doesn't compile**: some layers can't see the ones they need. Fix the visibility first, then fill in the `todo!()` bodies.

## 1 · Open exactly these paths

The hidden tests are a separate crate, so they can only use public paths:

| path | used for |
|---|---|
| `task::pac::Gpio` | the simulated register block (already public) |
| `task::hal::gpio::Output` | `Output::new(&mut Gpio, pin)`, `.pin()`, `.set_high(&mut Gpio)`, `.set_low(&mut Gpio)`, `.is_set_high(&Gpio)` |
| `task::drivers::led::Led` | `Led::new(Output, active_low)`, `.on(&mut Gpio)`, `.off(&mut Gpio)`, `.is_on(&Gpio)` |
| `task::app::App`, `task::app::STATUS_LED_PIN` | `App::init(&mut Gpio)`, `.tick(&mut Gpio, t_ms, fault)`, `.led()` |
| `task::Led` | a **re-export** of `drivers::led::Led` (`pub use`) |

**Keep private** what should stay private: the `pin` field of `Output`, the `mask` helper, and the fields of `Led` and `App`. Making everything `pub` would compile, but it breaks the layering. The `app` module brings its types into scope with `use super::…`.

## 2 · `Output::set_high` / `Output::set_low`
Set (`out |= mask`) or clear (`out &= !mask`) **only this pin's bit** in `regs.out`. Every other bit stays as it was.

## 3 · `Led::on` / `Led::off` / `Led::is_on`
An active-high LED is lit when its pin is HIGH. An **active-low** LED (`active_low == true`) is lit when its pin is LOW: it's wired from 3.3 V through a resistor into the pin. That's the SuperMini's blue LED on GPIO8. `is_on` reads the pin level with `is_set_high` and takes `active_low` into account.

## 4 · `App::tick(&self, regs, t_ms: u32, fault: bool)`
Drive the status LED from the millisecond time:

- normal heartbeat: LED **on** while `t_ms % 1000 < 100`, off otherwise
- `fault == true`: fast blink, **on** while `t_ms % 200 < 100`

The test samples 3 s of both patterns and plots them.

```hint
Work through the compiler errors from the top. Each one names the item that is private or not found. A private module is opened with `pub mod gpio`, a private function with `pub fn new`.
```

```hint
`use` declarations at the crate root don't reach into `mod app { … }`. Each module needs its own:

    use super::drivers::led::Led;
    use super::hal::gpio::Output;
    use super::pac::Gpio;
```

```hint
The re-export goes at the very end of the file, at the crate root:

    pub use drivers::led::Led;
```

```hint
For `is_on`: an LED is lit when the pin level differs from `active_low`. `self.out.is_set_high(regs) != self.active_low` covers both wirings in one expression.
```
