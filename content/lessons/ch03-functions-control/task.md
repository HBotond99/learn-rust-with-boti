# Task: thermostat & heart-rate monitor

## 1 · `clamp_percent(x: i32) -> u8`
Clamp a controller output to a valid PWM duty cycle `0..=100`. Use **`if` as an expression**.

## 2 · `heater_command(temp_c, setpoint_c, band_c, heater_on) -> bool`
A hysteresis thermostat:
- temperature **strictly below** `setpoint − band/2` → `true` (heat)
- temperature **strictly above** `setpoint + band/2` → `false`
- otherwise → keep the current state `heater_on`

The test runs a room simulation with your controller and plots it.

## 3 · `count_beats(signal: [f32; 300], high: f32, low: f32) -> u32`
A Schmitt-trigger beat detector (see the last slides). Start **armed**. Count a beat when an armed detector sees a sample `> high`, then disarm. Re-arm when a sample is `< low`.

## 4 · `heart_rate_bpm(beats: u32, duration_s: u32) -> u32`
Beats per minute. If `duration_s` is `0`, return `0` instead of dividing by zero.

```hint
For 1, an `if / else if / else` chain where every branch ends in a value. Convert the final `i32` to `u8` with `as u8`. That's safe here *because* you just made sure it is in 0..=100.
```

```hint
For 2, `band_c / 2.0`. Float literals need the `.0`, because `2` is an integer and Rust won't mix them.
```

```hint
For 3, you need two `mut` variables: a counter and an `armed: bool`. Loop with `for s in signal { … }`.
```

```hint
For 4, an early exit looks like this:

    if duration_s == 0 {
        return 0;
    }
```
