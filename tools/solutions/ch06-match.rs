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

/// the state machine. One `match (state, event)` with the rules
/// from the task, in that order. Anything not listed: state unchanged.
pub fn next(state: PumpState, event: Event) -> PumpState {
    use AlarmKind::*;
    use PumpState::*;
    match (state, event) {
        // alarms latch until a person acknowledges them
        (Alarm(AirInLine), Event::AlarmAck) => Idle,
        (Alarm(Occlusion { .. }), Event::AlarmAck) => Ready,
        (s @ Alarm(_), _) => s,
    
        (_, Event::Stop) => Idle,
    
        (Priming { .. } | Infusing { .. }, Event::AirDetected) => Alarm(AirInLine),
        (Infusing { .. }, Event::Pressure { kpa }) if kpa > OCCLUSION_KPA => Alarm(Occlusion { kpa }),
    
        (Idle, Event::Prime) => Priming { remaining_ml: PRIME_VOLUME_ML },
        (Priming { remaining_ml }, Event::Tick { dt_s }) => {
            let left = remaining_ml - PRIME_RATE_ML_S * dt_s;
            if left <= 0.0 { Ready } else { Priming { remaining_ml: left } }
        }
        (Ready, Event::Start { rate_ml_h, vtbi_ml })
            if (MIN_RATE_ML_H..=MAX_RATE_ML_H).contains(&rate_ml_h) && vtbi_ml > 0.0 =>
        {
            Infusing { rate_ml_h, remaining_ml: vtbi_ml }
        }
        (Infusing { rate_ml_h, remaining_ml }, Event::Tick { dt_s }) => {
            let left = remaining_ml - rate_ml_h * dt_s / 3600.0;
            if left <= 0.0 { Complete } else { Infusing { rate_ml_h, remaining_ml: left } }
        }
        (Infusing { rate_ml_h, remaining_ml }, Event::Pause) => Paused { rate_ml_h, remaining_ml },
        (Paused { rate_ml_h, remaining_ml }, Event::Resume) => Infusing { rate_ml_h, remaining_ml },
    
        (s, _) => s,
    }
}

/// true while fluid is being pumped (Priming, Infusing).
/// List every variant explicitly: no `_`, so a new state forces a decision here.
pub fn motor_enabled(state: &PumpState) -> bool {
    match state {
        PumpState::Priming { .. } | PumpState::Infusing { .. } => true,
        PumpState::Idle
        | PumpState::Ready
        | PumpState::Paused { .. }
        | PumpState::Complete
        | PumpState::Alarm(_) => false,
    }
}

/// Some(remaining_ml) while Infusing or Paused, otherwise None.
/// Use `if let` with an or-pattern.
pub fn remaining_ml(state: &PumpState) -> Option<f32> {
    if let PumpState::Infusing { remaining_ml, .. } | PumpState::Paused { remaining_ml, .. } = state {
        Some(*remaining_ml)
    } else {
        None
    }
}

/// "OCCLUSION 95 kPa" / "AIR IN LINE" in an alarm state, otherwise None.
/// Start with `let PumpState::Alarm(kind) = state else { … };`
pub fn alarm_message(state: &PumpState) -> Option<String> {
    let PumpState::Alarm(kind) = state else {
        return None;
    };
    Some(match kind {
        AlarmKind::Occlusion { kpa } => format!("OCCLUSION {kpa:.0} kPa"),
        AlarmKind::AirInLine => String::from("AIR IN LINE"),
    })
}
