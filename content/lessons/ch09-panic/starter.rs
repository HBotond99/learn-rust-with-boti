//! Chapter 9.1 & 9.3 — panic! and when it is acceptable
//! Press Ctrl+Enter to compile and run the tests.

/// Linear sensor calibration: value = raw * gain + offset.
/// Invariant (checked in `new`): gain is finite and non-zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Calibration {
    gain: f32,
    offset: f32,
}

impl Calibration {
    /// TODO 1: panic with "gain must be finite" / "gain must be non-zero"
    pub fn new(gain: f32, offset: f32) -> Calibration {
        todo!()
    }

    /// TODO 2: raw * gain + offset
    pub fn apply(&self, raw: u16) -> f32 {
        todo!()
    }
}

/// TODO 3: median of a filter window; panic with "median of an empty window"
pub fn median(window: &mut [u16]) -> u16 {
    todo!()
}

/// TODO 4: clock_hz / divider with checked_div + expect("clock divider must be non-zero")
pub fn sample_rate_hz(clock_hz: u32, divider: u32) -> u32 {
    todo!()
}

/// TODO 5: weight_kg * mg_per_kg, or None for invalid input. Must never panic.
pub fn checked_dose(weight_kg: f32, mg_per_kg: f32, max_mg: f32) -> Option<f32> {
    todo!()
}
