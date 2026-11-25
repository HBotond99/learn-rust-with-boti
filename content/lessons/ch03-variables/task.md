# Task: timer, stepper & sensor

You are setting up the firmware for a small lab instrument: a hardware timer running at 16 MHz, a stepper-motor stage and a temperature sensor.

## 1 · Timer constants
Declare two **public** constants:
- `TIMER_FREQ_HZ`: a `u32`, 16 MHz. Use `_` separators.
- `TICKS_PER_MS`: a `u32` **computed from** `TIMER_FREQ_HZ` (don't type 16000 by hand).

`pub const` makes them visible to the tests, which are a separate crate.

## 2 · Fix the stepper function
`integrate_steps` does not compile. Read the compiler error (press **Ctrl+Enter**), then make the **smallest** change that fixes it.

## 3 · Ticks to milliseconds
Implement `ticks_to_ms(ticks)` using your constant. Integer division is fine (it rounds down).

## 4 · Sensor conversion with shadowing
The sensor reports hundredths of a degree plus a self-heating offset of `500`.
Inside `sensor_to_celsius`, use **shadowing** (`let t = …`) for each step: remove the offset, then convert to whole degrees.

```hint
For task 1, a constant can use another constant:

    pub const B: u32 = A / 1_000;
```

```hint
For task 2, the compiler says *"cannot assign twice to immutable variable"*. Which variable is assigned in the loop? It needs a little keyword.
```

```hint
For task 3, the last expression of a function (with **no semicolon**) is its return value:

    pub fn ticks_to_ms(ticks: u32) -> u32 {
        ticks / SOMETHING
    }
```
