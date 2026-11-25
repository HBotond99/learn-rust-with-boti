pub fn raw_to_millivolts(raw: u16, table: &[(u16, u32)]) -> u32 {
    let (first, last) = match (table.first(), table.last()) {
        (Some(f), Some(l)) => (*f, *l),
        _ => return 0,
    };
    if raw <= first.0 {
        return first.1;
    }
    if raw >= last.0 {
        return last.1;
    }
    for w in table.windows(2) {
        let (r0, m0) = w[0];
        let (r1, m1) = w[1];
        if raw >= r0 && raw <= r1 {
            if r1 == r0 {
                return m0;
            }
            let num = (raw - r0) as i64 * (m1 as i64 - m0 as i64);
            return (m0 as i64 + num / (r1 - r0) as i64) as u32;
        }
    }
    last.1
}

pub fn ledc_max_duty_bits(freq_hz: u32, clk_hz: u32) -> Option<u8> {
    if freq_hz == 0 {
        return None;
    }
    let mut best = None;
    for bits in 1..=14u8 {
        if (freq_hz as u64) << bits <= clk_hz as u64 {
            best = Some(bits);
        }
    }
    best
}

pub fn duty_counts(percent: f32, bits: u8) -> u32 {
    let p = if percent.is_nan() { 0.0 } else { percent.clamp(0.0, 100.0) };
    let full = (1u32 << bits) as f32;
    (p / 100.0 * full).round() as u32
}

pub struct Ema {
    alpha: f32,
    state: Option<f32>,
}

impl Ema {
    pub fn new(alpha: f32) -> Self {
        Ema { alpha, state: None }
    }

    pub fn update(&mut self, x: f32) -> f32 {
        let y = match self.state {
            None => x,
            Some(prev) => prev + self.alpha * (x - prev),
        };
        self.state = Some(y);
        y
    }
}

pub struct PiController {
    kp: f32,
    ki: f32,
    out_min: f32,
    out_max: f32,
    integral: f32,
}

impl PiController {
    pub fn new(kp: f32, ki: f32, out_min: f32, out_max: f32) -> Self {
        PiController { kp, ki, out_min, out_max, integral: 0.0 }
    }

    pub fn update(&mut self, setpoint: f32, measured: f32, dt_s: f32) -> f32 {
        let e = setpoint - measured;
        let candidate = self.integral + e * dt_s;
        let u = self.kp * e + self.ki * candidate;
        if u > self.out_max {
            if e < 0.0 {
                self.integral = candidate;
            }
            self.out_max
        } else if u < self.out_min {
            if e > 0.0 {
                self.integral = candidate;
            }
            self.out_min
        } else {
            self.integral = candidate;
            u
        }
    }
}
