//! Chapter 13.2–13.4 — Iterators: FIR filter & 2D convolution
//! Press Ctrl+Enter to compile and run the tests.

/// TODO 1: FIR filter, "valid" part only: one output per window of taps.len() samples
pub fn fir(signal: &[f32], taps: &[f32]) -> Vec<f32> {
    todo!()
}

/// TODO 2: root mean square; 0.0 for an empty slice
pub fn rms(signal: &[f32]) -> f32 {
    todo!()
}

/// TODO 3: 3×3 convolution, replicate border, divide, clamp to 0..=255
pub fn convolve3x3(img: &[u8], width: usize, height: usize, kernel: [[i32; 3]; 3], divisor: i32) -> Vec<u8> {
    todo!()
}

/// TODO 4: Sobel edge magnitude |gx| + |gy|, clamped to 255
pub fn sobel_magnitude(img: &[u8], width: usize, height: usize) -> Vec<u8> {
    todo!()
}

/// TODO 5: an infinite sine generator
pub struct SineSource {
    n: u32,
    freq_hz: f32,
    sample_rate_hz: f32,
    amplitude: f32,
}

impl SineSource {
    pub fn new(freq_hz: f32, sample_rate_hz: f32, amplitude: f32) -> SineSource {
        todo!()
    }
}

impl Iterator for SineSource {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        todo!()
    }
}

/// TODO 6: a finite ramp start, start+step, … <= stop (no overflow!)
pub struct Ramp {
    next: Option<u16>,
    stop: u16,
    step: u16,
}

impl Ramp {
    pub fn new(start: u16, stop: u16, step: u16) -> Ramp {
        todo!()
    }
}

impl Iterator for Ramp {
    type Item = u16;
    fn next(&mut self) -> Option<u16> {
        todo!()
    }
}
