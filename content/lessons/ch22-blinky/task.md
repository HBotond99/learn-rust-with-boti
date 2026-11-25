# Task: a heartbeat LED, tested without a board

The `Pin` trait is given. It is what your firmware would implement for esp-hal's `Output`.

## 1 · `impl Pin for MockPin`
`MockPin` stands in for real hardware. `MockPin::new()` (given) starts low with an empty log.
- `set_high()` / `set_low()` set the level **and** push the new level (`true` = high) onto `self.log`, every call, even if the level didn't change.
- `is_set_high()` returns the current level.

## 2 · `impl<P: Pin> Pin for ActiveLow<P>`
`ActiveLow::new(inner)` and `into_inner(self)` are given. Implement the trait so that the **logical** level is the inverse of the physical pin:
- `set_high()` → `inner.set_low()`, and `set_low()` → `inner.set_high()`
- `is_set_high()` → `true` when the inner pin is **low**

## 3 · `heartbeat_pattern(t_ms: u32) -> bool`
A double blink with a period of 1000 ms. Within each period (`p = t_ms % 1000`) the LED is on for `0 <= p < 100` and `200 <= p < 300`, off otherwise.

## 4 · `Blinker<P: Pin>`
A non-blocking blinker:
- `Blinker::new(pin, on_ms, off_ms)` stores the pin, switches it **on** (`set_high()`) and starts the on-phase. Treat a duration of `0` as `1` so the blinker can't get stuck.
- `tick(&mut self, elapsed_ms)` advances time. Whenever the current phase runs out, toggle the pin (one `set_high()`/`set_low()` call per toggle) and start the next phase. **Carry the leftover time over**, and handle one big `elapsed_ms` that spans several phases.
- `is_on()` returns the logical state, and `pin()` returns `&P` so tests can inspect the mock.

Example, 250 ms on / 750 ms off: after `tick(2500)` the blinker is off, and the pin was toggled 5 times (on→off at 250, off→on at 1000, …, on→off at 2250).

```hint
For 1 and 2, the trait methods take `&mut self` / `&self`, so the bodies are one or two lines each. In `ActiveLow`, call the inner pin's methods: `self.inner.set_low()`.
```

```hint
For 3, `let p = t_ms % 1000;` and a boolean expression. `(200..300).contains(&p)` reads nicely.
```

```hint
For 4, keep `remaining_ms` (time left in the current phase). In `tick`, loop:

    let mut left = elapsed_ms;
    while left >= self.remaining_ms {
        left -= self.remaining_ms;
        // toggle the pin, flip self.on,
        // self.remaining_ms = the new phase's duration
    }
    self.remaining_ms -= left;
```

```hint
Because `tick` and the toggle both need the pin and the durations, it's easiest to toggle inline in the loop rather than calling a helper method that borrows `self` again. Use `on_ms.max(1)` in `new`.
```
