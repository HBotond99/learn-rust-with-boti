# Task: the embedded-hal contract

The traits `OutputPin` and `DelayMs` are given. The tests supply **mock** pins and a mock delay that record a timeline (pin, level, time in ms), and check your waveforms against it.

## 1 · `impl OutputPin for LedPin`
`LedPin { is_high, rising_edges }` is a software model of an LED. `LedPin::new()` starts low with `0` edges.
- `set_high`: `is_high = true`, and count a rising edge **only** on a low → high transition. Calling `set_high` on a pin that's already high is not an edge.
- `set_low`: `is_high = false`.

## 2 · default method `OutputPin::set_state(&mut self, high: bool)`
Write the default body in the trait: call `set_high()` for `true`, `set_low()` for `false`. The mock pins in the tests don't override it, so they use your default.

## 3 · `pulse(pin: &mut impl OutputPin, delay: &mut impl DelayMs, width_ms: u32)`
`set_high`, wait `width_ms`, `set_low`. Nothing else (no wait after the low edge).

## 4 · `Blinker<P: OutputPin, D: DelayMs>`
- `new(pin: P, delay: D) -> Self`
- `blink(&mut self, times: u32, on_ms: u32, off_ms: u32)`: repeat `times` times: high, wait `on_ms`, low, wait `off_ms`. So `blink(3, 100, 50)` takes 450 ms.
- `release(self) -> (P, D)`: give the pin and the delay back (the HAL pattern of "free the peripherals").

## 5 · `StepperDriver<S, R, D>` (step pin, direction pin, delay)
- `new(step: S, dir: R, delay: D) -> Self`, position `0`.
- `move_steps(&mut self, steps: i32, half_period_ms: u32)`:
  - `steps == 0`: do **nothing** (no pin changes, no delay).
  - otherwise first set `dir` high for `steps > 0`, low for `steps < 0`.
  - then `|steps|` times: a pulse of `half_period_ms` on `step`, followed by a wait of `half_period_ms`.
  - `position += steps`.
- `position(&self) -> i32`

## 6 · `impl<P: OutputPin> OutputPin for ActiveLow<P>`
`active_low(pin)` already returns `impl OutputPin`. Make the adapter work: `set_high` drives the inner pin **low** and vice versa.

```hint
For 1, check the old state before you change it:

    if !self.is_high {
        self.rising_edges += 1;
    }
    self.is_high = true;
```

```hint
For 2, a default method body lives inside the `trait` block and may call the other trait methods via `self`. For 3 you can call trait methods on `pin` and `delay` directly: `impl OutputPin` is a generic type with that bound.
```

```hint
For 4 and 5, the methods go in `impl<P: OutputPin, D: DelayMs> Blinker<P, D> { … }` (and the `where` form for the stepper). `release` takes `self` by value and returns `(self.pin, self.delay)`. In `move_steps` you can reuse `pulse(&mut self.step, &mut self.delay, half_period_ms)`, and `steps.unsigned_abs()` gives the step count as `u32`.
```
