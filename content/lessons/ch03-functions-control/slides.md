# Functions: typed interfaces

```rust
fn duty_from_error(error_mc: i32, kp: i32) -> i32 {
    kp * error_mc / 1000
}
```

- `fn name(param: Type, …) -> ReturnType`
- **Parameter and return types are mandatory.** Inside a function the compiler infers types, but function *signatures* are always explicit.
- snake_case names. Order doesn't matter: you can call a function defined further down the file.

```why
A function signature is a **contract**, like the interface drawing of a part. Requiring the types means a change inside one function can never silently change what other modules see. In firmware this is the boundary between your control law and the HAL.
```

```book
[3.3 Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html) · [3.5 Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
```

---

# Expressions vs. statements: the semicolon matters

Almost everything in Rust is an **expression** that produces a value. A `;` turns an expression into a **statement**, and the value is thrown away.

```rust
fn ticks_to_ms(ticks: u32) -> u32 {
    ticks / 16_000          // ✅ last expression = return value
}

fn ticks_to_ms_broken(ticks: u32) -> u32 {
    ticks / 16_000;         // ❌ error[E0308]: mismatched types
}                           //    expected `u32`, found `()`
                            //    help: remove this semicolon
```

`()` (pronounced *"unit"*) is the empty value: what a block returns when it ends in a statement.

`return x;` exists for **early** exits; for the normal last value, just leave off the semicolon.

---

# `if` is an expression

```rust
let duty = if request > 100 {
    100
} else if request < 0 {
    0
} else {
    request
};
```

- The condition must be a **`bool`**. `if count {` doesn't compile, because there's no "non-zero means true" like in C.
- All branches must produce the **same type**.
- No ternary `?:` operator is needed, since `if` already returns a value.

```eng
That's an **actuator saturation** block written as one expression: the controller's output is clamped to what the hardware can physically do (0–100 % PWM duty).
```

---

# Three loops

```rust
// 1. loop: forever, until `break`. The firmware super-loop.
loop {
    let t = read_temperature();
    let on = heater_command(t, 21.0, 1.0, on);
    set_relay(on);
}

// 2. loop with a value: retry with a budget
let mut tries = 0;
let status = loop {
    tries += 1;
    if sensor_ready() { break Ok(read()); }
    if tries == 100 { break Err("sensor timeout"); }
};

// 3. while / for
while !button_pressed() { /* wait */ }
for i in 0..8 { /* 0,1,…,7 */ }
for s in samples { /* each element */ }
```

Ranges: `0..8` excludes 8, `0..=8` includes it. Labels like `'outer: for …` + `break 'outer;` let you exit nested loops, e.g. scanning image rows and columns.

---

# The control loop, in code

Every embedded control system is the same loop: **measure → decide → act**, forever.

```visual
{ "type": "controlloop", "title": "Thermostat as a feedback loop", "setpoint": "21 °C", "controller": "heater_command()", "plant": "room", "sensor": "thermistor" }
```

```rust
loop {
    let measured = read_temperature();                       // sensor
    heater_on = heater_command(measured, 21.0, 1.0, heater_on); // controller
    relay.set(heater_on);                                    // actuator → plant
    delay_ms(100);
}
```

The controller itself is a **pure function**: inputs in, decision out, no hardware access. So it can be tested on your PC, which is exactly what the task does.

---

# Hysteresis: why a single threshold is not enough

Simple rule: *heater on below 21 °C, off above*. With a noisy sensor, the measurement wobbles around 21.0, and the relay **chatters**, switching many times per second and wearing out.

Fix: **two** thresholds. Switch on below `setpoint − band/2`, off above `setpoint + band/2`, and **in between, keep the previous state**. Drag the band to 0 and watch the relay counter:

```visual
{ "type": "thermostat", "setpoint": 21 }
```

That's why `heater_command` needs `heater_on` (the current state) as a parameter: inside the band, the answer depends on history.

---

# The same idea in biomedical signals: counting heartbeats

A **PPG** (photoplethysmogram, the pulse-oximeter signal) has a main systolic peak and a smaller *dicrotic* bump per beat, plus noise. To count beats:

- A beat is counted when the signal rises **above `high`** while the detector is **armed**.
- Counting **disarms** the detector; it re-arms only after the signal falls **below `low`**.

That's a **Schmitt trigger** in software: noise around a single threshold can't produce double counts.

```rust
let mut armed = true;
for s in signal {
    if armed && s > high { beats += 1; armed = false; }
    else if !armed && s < low { armed = true; }
}
```

Heart rate then follows from `beats × 60 / seconds`.

```eng
Same hysteresis, three domains: a relay controller, a comparator with positive feedback (Schmitt trigger), and an R-peak / pulse detector in a patient monitor.
```

---

# Recap

- `fn f(x: T) -> R { … }`: signatures are always typed. The last expression **without `;`** is the return value.
- `if` is an expression; the condition must be `bool`; branches must have the same type.
- `loop` (forever, can `break value`), `while cond`, `for x in range/array`.
- Firmware = `loop { measure; decide; act; }`. Keep the *decide* part a pure, testable function.
- Hysteresis = state + two thresholds. It stops chattering relays and double-counted heartbeats.

**Task:** clamp a duty cycle, write the thermostat controller (the test simulates a room with it), and build a heart-rate detector for a PPG signal.
