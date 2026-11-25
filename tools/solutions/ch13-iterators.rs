pub fn fir(signal: &[f32], taps: &[f32]) -> Vec<f32> {
    if taps.is_empty() {
        return Vec::new();
    }
    signal
        .windows(taps.len())
        .map(|w| w.iter().zip(taps).map(|(s, t)| s * t).sum())
        .collect()
}

pub fn rms(signal: &[f32]) -> f32 {
    if signal.is_empty() {
        return 0.0;
    }
    (signal.iter().map(|x| x * x).sum::<f32>() / signal.len() as f32).sqrt()
}

/// Weighted 3×3 sum around (x, y) with a replicate border.
fn weighted_sum(img: &[u8], width: usize, height: usize, kernel: &[[i32; 3]; 3], x: usize, y: usize) -> i32 {
    let px = |x: isize, y: isize| {
        let x = x.clamp(0, width as isize - 1) as usize;
        let y = y.clamp(0, height as isize - 1) as usize;
        img[y * width + x] as i32
    };
    kernel
        .iter()
        .enumerate()
        .flat_map(|(dy, row)| row.iter().enumerate().map(move |(dx, &k)| (dx, dy, k)))
        .map(|(dx, dy, k)| k * px(x as isize + dx as isize - 1, y as isize + dy as isize - 1))
        .sum()
}

pub fn convolve3x3(img: &[u8], width: usize, height: usize, kernel: [[i32; 3]; 3], divisor: i32) -> Vec<u8> {
    let d = if divisor == 0 { 1 } else { divisor };
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| (weighted_sum(img, width, height, &kernel, x, y) / d).clamp(0, 255) as u8)
        .collect()
}

pub fn sobel_magnitude(img: &[u8], width: usize, height: usize) -> Vec<u8> {
    const GX: [[i32; 3]; 3] = [[-1, 0, 1], [-2, 0, 2], [-1, 0, 1]];
    const GY: [[i32; 3]; 3] = [[-1, -2, -1], [0, 0, 0], [1, 2, 1]];
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| {
            let gx = weighted_sum(img, width, height, &GX, x, y);
            let gy = weighted_sum(img, width, height, &GY, x, y);
            (gx.abs() + gy.abs()).min(255) as u8
        })
        .collect()
}

pub struct SineSource {
    n: u32,
    freq_hz: f32,
    sample_rate_hz: f32,
    amplitude: f32,
}

impl SineSource {
    pub fn new(freq_hz: f32, sample_rate_hz: f32, amplitude: f32) -> SineSource {
        SineSource { n: 0, freq_hz, sample_rate_hz, amplitude }
    }
}

impl Iterator for SineSource {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let t = self.n as f32 / self.sample_rate_hz;
        self.n = self.n.wrapping_add(1);
        Some(self.amplitude * (2.0 * std::f32::consts::PI * self.freq_hz * t).sin())
    }
}

pub struct Ramp {
    next: Option<u16>,
    stop: u16,
    step: u16,
}

impl Ramp {
    pub fn new(start: u16, stop: u16, step: u16) -> Ramp {
        let next = if step == 0 || start > stop { None } else { Some(start) };
        Ramp { next, stop, step }
    }
}

impl Iterator for Ramp {
    type Item = u16;
    fn next(&mut self) -> Option<u16> {
        let current = self.next?;
        self.next = current.checked_add(self.step).filter(|&n| n <= self.stop);
        Some(current)
    }
}
