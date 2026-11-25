# Methods: functions that belong to a type

In the last lesson the functions took the struct as a parameter: `stall_current(&motor, v)`. A **method** lives inside an `impl` block and is called with dot syntax:

```rust
struct DcMotor { r_ohm: f32, ke: f32, kt: f32, b: f32 /* … */ }

impl DcMotor {
    fn stall_current(&self, v: f32) -> f32 {
        v / self.r_ohm
    }
}

let i = motor.stall_current(12.0);   // instead of stall_current(&motor, 12.0)
```

- The first parameter is always `self`, in one of three forms (next slide).
- `motor.stall_current(12.0)` is sugar for `DcMotor::stall_current(&motor, 12.0)`. Rust adds the `&` / `&mut` for you (**automatic referencing**).

```why
Methods keep the operations next to the data they act on. Your editor lists them after typing `motor.`, and the signature tells you at a glance whether a call **reads**, **changes** or **consumes** the value.
```

```book
[5.3 Method Syntax](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)
```

---

# `&self`, `&mut self`, `self`

| receiver | means | the caller keeps… | typical use |
|---|---|---|---|
| `&self` | shared borrow: read only | the value, unchanged | getters, computations |
| `&mut self` | exclusive borrow: may modify | the value, possibly changed | `update`, `reset`, `write` |
| `self` | takes ownership | nothing (it's moved) | builders, conversions, `into_…` |

```rust
impl Pid {
    fn integral(&self) -> f32 { self.integral }                 // read
    fn reset(&mut self) { self.integral = 0.0; }               // modify
    fn with_limits(self, min: f32, max: f32) -> Pid {          // consume & return
        Pid { out_min: min, out_max: max, ..self }
    }
}
```

These are exactly the chapter 4 borrowing rules. While someone holds `&mut pid`, nobody else can read it.

```eng
In firmware, the `&mut self` on `update` documents a real constraint: the controller has internal state (the integral) and must be stepped by **one** caller at a fixed rate. If an interrupt handler also wants it, the compiler forces you to share it explicitly (chapter 15).
```

---

# Associated functions: `new` and friends

A function in an `impl` block **without** `self` is an *associated function*. Call it with `Type::name(…)`:

```rust
impl Pid {
    pub fn new(kp: f32, ki: f32, kd: f32, dt: f32) -> Self {
        Self {
            kp, ki, kd, dt,
            integral: 0.0,
            prev_error: 0.0,
            first: true,
            out_min: f32::NEG_INFINITY,
            out_max: f32::INFINITY,
        }
    }
}

let pid = Pid::new(0.02, 2.0, 0.000_02, 0.001);
```

- `Self` is an alias for the type in the `impl` block.
- `new` is a **convention**, not a keyword. Rust has no constructors. You'll also see `from_…`, `with_…`, `default()`.
- `String::from("…")` and `Vec::new()` are associated functions too.

---

# Private fields, public methods

```rust
pub struct Pid {
    kp: f32,          // no `pub`: only code in this module can touch it
    integral: f32,
    // …
}
```

Users of your crate can't write `pid.integral = 1e9;`. They must go through `update` and `reset`, so the controller's **invariants** (the integral only changes through anti-windup-checked updates, the output always stays inside its limits) hold everywhere.

You can split methods over **several `impl` blocks**. That's handy to separate configuration from the runtime loop, or (later) to implement traits:

```rust
impl Pid { /* new, with_limits */ }
impl Pid { /* update, reset, integral */ }
```

---

# The discrete PID controller

Every `dt` seconds:

```text
e  = setpoint − measured
P  = kp · e
I  = ki · Σ e·dt                 (the integral, stored in the struct)
D  = kd · (e − e_prev) / dt      (0 on the very first update)
u  = clamp(P + I + D, out_min, out_max)
```

```visual
{ "type": "controlloop", "title": "Motor speed loop", "setpoint": "1000 rad/s", "controller": "Pid::update()", "plant": "DC motor", "sensor": "encoder" }
```

- **P** reacts to the present error, **I** removes the steady-state error, **D** damps fast changes.
- The struct holds the *memory*: `integral`, `prev_error`, `first`. That's why `update` takes `&mut self`.

---

# Integrator windup

The motor driver can give at most **12 V**. During a big setpoint step the output sits at the limit for a while, but the error is still large, so the integral keeps growing. When the speed finally reaches the setpoint, that oversized integral pushes far past it.

```visual
{"type":"plot","title":"Same gains, 12 V limit: with and without anti-windup","xLabel":"time (×4 ms)","yLabel":"speed (rad/s)","series":[{"name":"no anti-windup","data":[223,404,552,672,770,850,915,968,1011,1046,1074,1098,1117,1132,1145,1155,1163,1170,1176,1178,1162,1134,1103,1074,1049,1029,1015,1005,999,996,995,994,995,996,997,998,999,999,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000]},{"name":"with anti-windup","data":[223,404,548,665,759,840,903,950,982,1002,1013,1017,1018,1016,1013,1010,1007,1005,1003,1001,1000,1000,1000,999,999,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000,1000]}],"hlines":[{"y":1000,"label":"setpoint"}]}
```

**Anti-windup by conditional integration:** compute the new integral, but **don't store it** if the output is saturated *and* the error would push it further into saturation:

```rust
let new_integral = self.integral + e * self.dt;
let u = p + self.ki * new_integral + d;
let pushing_up   = u > self.out_max && e > 0.0;
let pushing_down = u < self.out_min && e < 0.0;
if !(pushing_up || pushing_down) {
    self.integral = new_integral;
}
```

---

# From PC test to ESP32-C3

The controller has no hardware in it: numbers in, number out. The same `impl Pid` runs in the test's motor simulation and in the firmware:

```rust
let mut pid = Pid::new(0.02, 2.0, 0.000_02, 0.001).with_limits(-12.0, 12.0);
loop {
    ticker.next().await;                         // 1 kHz, embassy timer
    let speed = encoder.speed_rad_s();
    let volts = pid.update(target, speed);
    pwm.set_duty(volts_to_duty(volts));
}
```

```eng
The ESP32-C3 has **no FPU**. `f32` math is done in software: a few dozen cycles per multiply, still fine for a 1 kHz loop at 160 MHz. For a 20 kHz current loop you'd switch to fixed-point integers (chapter 3 types), and the struct + methods design stays exactly the same.
```

---

# Recap

- Methods live in `impl Type { … }` and take `self` first: `&self` reads, `&mut self` modifies, `self` consumes.
- Dot calls auto-reference: `pid.update(…)` = `Pid::update(&mut pid, …)`.
- Associated functions have no `self`: `Pid::new(…)`. `Self` names the type. Several `impl` blocks are allowed.
- Private fields + public methods protect invariants.
- PID = struct (gains + memory) + `update(&mut self)`. Clamp the output, and stop integrating while saturated.

**Task:** implement `Pid` with `new`, `with_limits`, `update`, `integral` and `reset`. The test closes the loop around a simulated DC motor and checks overshoot and settling time.
