//! Chapter 5.3 — Methods: a PID controller
//! Press Ctrl+Enter to compile and run the tests.

/// Discrete PID controller with output clamping and anti-windup.
/// The fields are private: users go through the methods.
/// (You may add or rename fields; the tests only use the methods.)
#[derive(Debug, Clone)]
pub struct Pid {
    kp: f32,
    ki: f32,
    kd: f32,
    /// sample period, s
    dt: f32,
    /// Σ e·dt
    integral: f32,
    prev_error: f32,
    /// true until the first update (no derivative on the first sample)
    first: bool,
    out_min: f32,
    out_max: f32,
}

// ---- construction ------------------------------------------------------------
impl Pid {
    /// TODO 1: associated function. Zero integral, prev_error 0, `first` = true,
    /// limits −∞ … +∞ (f32::NEG_INFINITY, f32::INFINITY).
    pub fn new(kp: f32, ki: f32, kd: f32, dt: f32) -> Self {
        todo!()
    }

    /// TODO 2: takes `self` by value, returns the same controller with new output limits
    pub fn with_limits(self, out_min: f32, out_max: f32) -> Self {
        todo!()
    }
}

// ---- runtime -------------------------------------------------------------------
impl Pid {
    /// TODO 3: one controller step (exact formula in the task)
    pub fn update(&mut self, setpoint: f32, measured: f32) -> f32 {
        todo!()
    }

    /// TODO 4: read-only access to the stored integral Σ e·dt
    pub fn integral(&self) -> f32 {
        todo!()
    }

    /// TODO 5: forget the history (integral, prev_error, first); keep gains and limits
    pub fn reset(&mut self) {
        todo!()
    }
}
