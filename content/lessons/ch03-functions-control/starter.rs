//! Chapter 3.3–3.5 — Functions & control flow
//! Press Ctrl+Enter to compile and run the tests.

/// TODO 1: clamp a controller output to a PWM duty cycle 0..=100
pub fn clamp_percent(x: i32) -> u8 {
    todo!()
}

/// TODO 2: hysteresis thermostat
/// below setpoint - band/2 -> heat, above setpoint + band/2 -> off,
/// in between -> keep the current state
pub fn heater_command(temp_c: f32, setpoint_c: f32, band_c: f32, heater_on: bool) -> bool {
    todo!()
}

/// TODO 3: Schmitt-trigger beat detector for a PPG signal (100 Hz, 3 s)
pub fn count_beats(signal: [f32; 300], high: f32, low: f32) -> u32 {
    todo!()
}

/// TODO 4: beats per minute; 0 when duration is 0
pub fn heart_rate_bpm(beats: u32, duration_s: u32) -> u32 {
    todo!()
}
