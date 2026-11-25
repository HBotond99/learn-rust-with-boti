#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Calibration {
    gain: f32,
    offset: f32,
}

impl Calibration {
    pub fn new(gain: f32, offset: f32) -> Calibration {
        assert!(gain.is_finite(), "gain must be finite, got {gain}");
        assert!(gain != 0.0, "gain must be non-zero");
        Calibration { gain, offset }
    }

    pub fn apply(&self, raw: u16) -> f32 {
        raw as f32 * self.gain + self.offset
    }
}

pub fn median(window: &mut [u16]) -> u16 {
    assert!(!window.is_empty(), "median of an empty window");
    window.sort_unstable();
    let n = window.len();
    if n % 2 == 1 {
        window[n / 2]
    } else {
        ((window[n / 2 - 1] as u32 + window[n / 2] as u32) / 2) as u16
    }
}

pub fn sample_rate_hz(clock_hz: u32, divider: u32) -> u32 {
    clock_hz
        .checked_div(divider)
        .expect("clock divider must be non-zero")
}

pub fn checked_dose(weight_kg: f32, mg_per_kg: f32, max_mg: f32) -> Option<f32> {
    if !weight_kg.is_finite() || weight_kg <= 0.0 || weight_kg > 300.0 {
        return None;
    }
    if !mg_per_kg.is_finite() || mg_per_kg < 0.0 {
        return None;
    }
    let dose = weight_kg * mg_per_kg;
    if dose > max_mg {
        return None;
    }
    Some(dose)
}
