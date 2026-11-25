
// ---- unit newtypes (tuple structs) -------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Volts(pub f32);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Amps(pub f32);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct RadPerSec(pub f32);

/// A free-running millisecond tick counter (wraps after ~49.7 days)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Millis(pub u32);

// ---- the motor model ----------------------------------------------------------

/// Brushed DC motor, SI units
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DcMotor {
    /// armature resistance, Ω
    pub r_ohm: f32,
    /// armature inductance, H
    pub l_h: f32,
    /// back-EMF constant, V·s/rad
    pub ke: f32,
    /// torque constant, N·m/A
    pub kt: f32,
    /// rotor inertia, kg·m²
    pub j: f32,
    /// viscous friction, N·m·s/rad
    pub b: f32,
}

/// The two state variables of the motor
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotorState {
    pub current: Amps,
    pub speed: RadPerSec,
}

/// build a DcMotor. Ke and Kt are both `k` (SI units).
/// Use field init shorthand for the parameters whose names match the fields.
pub fn motor_from_datasheet(r_ohm: f32, l_h: f32, k: f32, j: f32, b: f32) -> DcMotor {
    DcMotor { r_ohm, l_h, ke: k, kt: k, j, b }
}

/// the same motor with a flywheel: inertia increased by `extra_j`,
/// every other field unchanged. Use struct update syntax (`..base`).
pub fn with_extra_inertia(base: DcMotor, extra_j: f32) -> DcMotor {
    DcMotor {
        j: base.j + extra_j,
        ..base
    }
}

/// stall current = V / R (rotor blocked, no back-EMF)
pub fn stall_current(m: &DcMotor, v: Volts) -> Amps {
    Amps(v.0 / m.r_ohm)
}

/// steady-state speed at constant voltage:
/// ω = Kt·V / (R·b + Kt·Ke)
pub fn steady_state_speed(m: &DcMotor, v: Volts) -> RadPerSec {
    RadPerSec(m.kt * v.0 / (m.r_ohm * m.b + m.kt * m.ke))
}

/// time from `earlier` to `later` on a wrapping u32 millisecond counter
pub fn elapsed(earlier: Millis, later: Millis) -> Millis {
    Millis(later.0.wrapping_sub(earlier.0))
}

/// one forward-Euler step of length `dt_s`.
/// di/dt = (V − R·i − Ke·ω) / L,   dω/dt = (Kt·i − b·ω) / J
/// Both derivatives are computed from the OLD state `s`.
pub fn euler_step(m: &DcMotor, s: MotorState, v: Volts, dt_s: f32) -> MotorState {
    let di = (v.0 - m.r_ohm * s.current.0 - m.ke * s.speed.0) / m.l_h;
    let dw = (m.kt * s.current.0 - m.b * s.speed.0) / m.j;
    MotorState {
        current: Amps(s.current.0 + di * dt_s),
        speed: RadPerSec(s.speed.0 + dw * dt_s),
    }
}
