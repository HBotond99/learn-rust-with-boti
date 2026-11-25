# Task: a PID controller for the motor speed loop

The starter gives you the `Pid` struct with private fields and two `impl` blocks. Fill in the methods. The tests only call methods, so you may change the fields if you like.

## 1 · `Pid::new(kp: f32, ki: f32, kd: f32, dt: f32) -> Self`
An associated function. Store the gains and `dt`. Integral `0.0`, `prev_error` `0.0`, `first` `true`, and **no limits**: `out_min = f32::NEG_INFINITY`, `out_max = f32::INFINITY`.

## 2 · `with_limits(self, out_min: f32, out_max: f32) -> Self`
Takes the controller **by value** and returns it with new output limits, so you can chain: `Pid::new(…).with_limits(-12.0, 12.0)`.

## 3 · `update(&mut self, setpoint: f32, measured: f32) -> f32`
Exactly this, in this order:

```text
e     = setpoint − measured
p     = kp · e
d     = 0                                  if this is the first update since new/reset
        kd · (e − prev_error) / dt          otherwise
i_new = integral + e · dt
u     = p + ki · i_new + d
store integral = i_new  UNLESS  (u > out_max AND e > 0)  OR  (u < out_min AND e < 0)
prev_error = e;  first = false
return u clamped to [out_min, out_max]
```

The returned value uses `i_new` even when the integral is not stored. It gets clamped anyway.

## 4 · `integral(&self) -> f32`
Return the stored integral `Σ e·dt`.

## 5 · `reset(&mut self)`
Clear the history: integral `0.0`, `prev_error` `0.0`, `first` `true`. Keep gains, `dt` and limits.

The last test closes the loop around a DC motor model (`K = 100 rad/s per V`, `τ = 20 ms`, 1 kHz), with gains `kp = 0.02, ki = 2.0, kd = 0.00002` and a ±12 V driver. Specification: overshoot below 5 %, settling into ±2 % in under 60 ms, and the speed recovers after a load step. Without anti-windup the same gains overshoot by about 18 %.

```hint
Inside methods, every field is reached through `self`: `self.kp * e`, `self.integral = i_new;`. Forgetting `self.` gives "cannot find value `kp` in this scope".
```

```hint
`with_limits` can use struct update syntax with `self` as the base:

    Self { out_min, out_max, ..self }
```

```hint
`if` is an expression, which is handy for the derivative:

    let d = if self.first { 0.0 } else { self.kd * (e - self.prev_error) / self.dt };
```

```hint
`f32` has `u.clamp(min, max)`. It works with infinite limits too.
```
