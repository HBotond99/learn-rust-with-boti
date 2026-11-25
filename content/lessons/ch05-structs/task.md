# Task: a DC motor model

The starter defines the types for you: the unit newtypes `Volts`, `Amps`, `RadPerSec`, `Millis`, the `DcMotor` struct and `MotorState`. Read them first. You write the functions.

## 1 · `motor_from_datasheet(r_ohm, l_h, k, j, b) -> DcMotor`
Build a motor. Both `ke` and `kt` are set to `k`. Use **field init shorthand** for every parameter whose name matches a field.

## 2 · `with_extra_inertia(base: DcMotor, extra_j: f32) -> DcMotor`
Return the same motor with `j` increased by `extra_j` (a flywheel on the shaft). Every other field is unchanged. Use **struct update syntax** `..base`.

## 3 · `stall_current(m: &DcMotor, v: Volts) -> Amps`
Rotor blocked, so there is no back-EMF: `i = V / R`.

## 4 · `steady_state_speed(m: &DcMotor, v: Volts) -> RadPerSec`
`ω = Kt·V / (R·b + Kt·Ke)`. With `b = 0` this becomes `V / Ke`.

## 5 · `elapsed(earlier: Millis, later: Millis) -> Millis`
Time between two readings of a free-running `u32` millisecond counter, correct across the wrap from `u32::MAX` to `0`.

## 6 · `euler_step(m: &DcMotor, s: MotorState, v: Volts, dt_s: f32) -> MotorState`
One forward-Euler step:

- `di/dt = (V − R·i − Ke·ω) / L`
- `dω/dt = (Kt·i − b·ω) / J`
- `i_new = i + di/dt · dt`, `ω_new = ω + dω/dt · dt`

**Both derivatives use the old state `s`.** Don't use the new current to compute the new speed. The test checks the exact numbers of the first two steps, then simulates 0.2 s and plots the step response.

```hint
Inside a function, reach into a newtype with `.0` and wrap the result again:

    Amps(v.0 / m.r_ohm)
```

```hint
Struct update syntax: the changed field first, `..base` last:

    DcMotor {
        j: base.j + extra_j,
        ..base
    }
```

```hint
For 5, plain `later.0 - earlier.0` panics in a debug build when the counter wrapped. You met the fix in chapter 3: `wrapping_sub`.
```

```hint
For 6, compute `di` and `dw` into two `let` bindings first, then build the new `MotorState { current: Amps(…), speed: RadPerSec(…) }`.
```
