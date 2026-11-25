//! Chapter 6.2–6.3 — match, if let, let-else
//! Press Ctrl+Enter to compile and run the tests.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlarmKind {
    /// line blocked; pressure that triggered the alarm
    Occlusion { kpa: f32 },
    AirInLine,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PumpState {
    Idle,
    Priming { remaining_ml: f32 },
    Ready,
    Infusing { rate_ml_h: f32, remaining_ml: f32 },
    Paused { rate_ml_h: f32, remaining_ml: f32 },
    Complete,
    Alarm(AlarmKind),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Prime,
    /// rate in ml/h, VTBI = volume to be infused, ml
    Start { rate_ml_h: f32, vtbi_ml: f32 },
    Pause,
    Resume,
    Stop,
    Tick { dt_s: f32 },
    Pressure { kpa: f32 },
    AirDetected,
    AlarmAck,
}

pub const PRIME_VOLUME_ML: f32 = 2.0;
pub const PRIME_RATE_ML_S: f32 = 0.5;
pub const OCCLUSION_KPA: f32 = 80.0;
pub const MIN_RATE_ML_H: f32 = 0.1;
pub const MAX_RATE_ML_H: f32 = 1200.0;

/// TODO 1: the state machine. One `match (state, event)` with the rules
/// from the task, in that order. Anything not listed: state unchanged.
pub fn next(state: PumpState, event: Event) -> PumpState {
    todo!()
}

/// TODO 2: true while fluid is being pumped (Priming, Infusing).
/// List every variant explicitly: no `_`, so a new state forces a decision here.
pub fn motor_enabled(state: &PumpState) -> bool {
    todo!()
}

/// TODO 3: Some(remaining_ml) while Infusing or Paused, otherwise None.
/// Use `if let` with an or-pattern.
pub fn remaining_ml(state: &PumpState) -> Option<f32> {
    todo!()
}

/// TODO 4: "OCCLUSION 95 kPa" / "AIR IN LINE" in an alarm state, otherwise None.
/// Start with `let PumpState::Alarm(kind) = state else { … };`
pub fn alarm_message(state: &PumpState) -> Option<String> {
    todo!()
}
