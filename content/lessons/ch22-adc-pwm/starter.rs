//! Chapter 22.2 — ADC sampling & PWM motor control (host-side logic)
//! Press Ctrl+Enter to compile and run the tests.

/// TODO 1: convert a raw 12-bit ADC reading to millivolts with a calibration table.
/// `table` holds (raw, millivolts) points sorted by raw. Interpolate linearly between
/// neighbours (integer maths, truncate). Clamp outside the table. Empty table → 0.
pub fn raw_to_millivolts(raw: u16, table: &[(u16, u32)]) -> u32 {
    todo!()
}

/// TODO 2: the largest LEDC duty resolution (1..=14 bits) for which
/// freq_hz * 2^bits <= clk_hz. None if not even 1 bit fits (or freq_hz == 0).
pub fn ledc_max_duty_bits(freq_hz: u32, clk_hz: u32) -> Option<u8> {
    todo!()
}

/// TODO 3: duty percent (clamped to 0..=100, NaN → 0) → LEDC counts 0..=2^bits, rounded
pub fn duty_counts(percent: f32, bits: u8) -> u32 {
    todo!()
}

/// TODO 4: exponential moving average y += alpha * (x - y); the first sample passes through
pub struct Ema {
    alpha: f32,
    state: Option<f32>,
}

impl Ema {
    pub fn new(alpha: f32) -> Self {
        todo!()
    }

    pub fn update(&mut self, x: f32) -> f32 {
        todo!()
    }
}

/// TODO 5: PI speed controller with output clamping and anti-windup
pub struct PiController {
    kp: f32,
    ki: f32,
    out_min: f32,
    out_max: f32,
    integral: f32,
}

impl PiController {
    pub fn new(kp: f32, ki: f32, out_min: f32, out_max: f32) -> Self {
        todo!()
    }

    /// returns the actuator command (PWM duty %) clamped to out_min..=out_max
    pub fn update(&mut self, setpoint: f32, measured: f32, dt_s: f32) -> f32 {
        todo!()
    }
}
