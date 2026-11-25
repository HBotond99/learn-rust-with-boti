#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlarmKind {
    Occlusion,
    AirInLine,
    DoorOpen,
    LowBattery,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PumpState {
    Idle,
    Priming { remaining_ml: f32 },
    Infusing { rate_ml_h: f32 },
    Alarm(AlarmKind),
}

/// Lowest and highest programmable infusion rate, ml/h
pub const MIN_RATE_ML_H: f32 = 0.1;
pub const MAX_RATE_ML_H: f32 = 1200.0;

/// Valid range of the line-pressure sensor, kPa
pub const PRESSURE_MIN_KPA: f32 = 0.0;
pub const PRESSURE_MAX_KPA: f32 = 200.0;

/// decode the alarm byte from the safety MCU
/// 1 → Occlusion, 2 → AirInLine, 3 → DoorOpen, 4 → LowBattery, anything else → None
pub fn alarm_from_code(code: u8) -> Option<AlarmKind> {
    match code {
        1 => Some(AlarmKind::Occlusion),
        2 => Some(AlarmKind::AirInLine),
        3 => Some(AlarmKind::DoorOpen),
        4 => Some(AlarmKind::LowBattery),
        _ => None,
    }
}

/// Some(PumpState::Infusing { .. }) if MIN_RATE_ML_H <= rate <= MAX_RATE_ML_H,
/// otherwise None (this includes NaN)
pub fn start_infusion(rate_ml_h: f32) -> Option<PumpState> {
    if rate_ml_h >= MIN_RATE_ML_H && rate_ml_h <= MAX_RATE_ML_H {
        Some(PumpState::Infusing { rate_ml_h })
    } else {
        None
    }
}

impl PumpState {
    /// Some(kind) when the pump is in an alarm state, otherwise None
    pub fn alarm(&self) -> Option<AlarmKind> {
        match self {
            PumpState::Alarm(kind) => Some(*kind),
            _ => None,
        }
    }

    /// volume delivered to the patient during `dt_s` seconds, in ml.
    /// Only Infusing delivers: rate_ml_h · dt_s / 3600. (Priming fluid goes to waste.)
    pub fn delivered_ml(&self, dt_s: f32) -> f32 {
        match self {
            PumpState::Infusing { rate_ml_h } => rate_ml_h * dt_s / 3600.0,
            _ => 0.0,
        }
    }
}

/// hold-last-valid filter. If `raw_kpa` is finite and within
/// PRESSURE_MIN_KPA..=PRESSURE_MAX_KPA return Some(raw_kpa), otherwise keep `last_valid`.
pub fn accept_reading(last_valid: Option<f32>, raw_kpa: f32) -> Option<f32> {
    if raw_kpa.is_finite() && raw_kpa >= PRESSURE_MIN_KPA && raw_kpa <= PRESSURE_MAX_KPA {
        Some(raw_kpa)
    } else {
        last_valid
    }
}

/// text for the display: Some(42.46) → "42.5 kPa", None → "--- kPa"
pub fn pressure_text(last_valid: Option<f32>) -> String {
    match last_valid {
        Some(p) => format!("{p:.1} kPa"),
        None => String::from("--- kPa"),
    }
}
