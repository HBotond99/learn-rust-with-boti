use task::*;

fn viz(name: &str, json: String) {
    if let Ok(dir) = std::env::var("VIZ_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")), json);
    }
}

fn join(v: &[f64]) -> String {
    v.iter()
        .map(|x| if x.is_finite() { format!("{x:.3}") } else { "null".into() })
        .collect::<Vec<_>>()
        .join(",")
}

/// Deterministic pseudo-random noise in [-0.5, 0.5)
struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32 - 0.5
    }
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn largest_works_for_counts_volts_and_pixels() {
    assert_eq!(largest(&[512, 4095, -3, 2048]), Some(4095), "i32 ADC counts");
    assert_eq!(largest(&[1.2f32, 3.3, 0.7]), Some(3.3f32), "f32 volts");
    assert_eq!(largest(&[17u8, 255, 0]), Some(255u8), "u8 pixels");
    assert_eq!(largest(&[-40i32, -12, -99]), Some(-12), "all negative: the largest is -12, not 0");
    let empty: [f32; 0] = [];
    assert_eq!(largest(&empty), None, "an empty slice has no largest element");
}

#[test]
fn moving_average_of_i32_adc_counts() {
    let mut ma = MovingAverage::new(4);
    assert_eq!(ma.push(100i32), 100.0, "one sample: mean is the sample itself");
    assert_eq!(ma.push(200), 150.0, "two samples, no zero padding");
    assert_eq!(ma.push(300), 200.0);
    assert_eq!(ma.push(400), 250.0, "window now full: (100+200+300+400)/4");
    assert_eq!(ma.push(500), 350.0, "100 must drop out: (200+300+400+500)/4");
    assert_eq!(ma.push(500), 425.0, "200 must drop out: (300+400+500+500)/4");
    assert_eq!(ma.push(1), 350.25, "(400+500+500+1)/4, not rounded to an integer");
}

#[test]
fn moving_average_of_f32_volts() {
    let mut ma = MovingAverage::new(2);
    let a = ma.push(1.5f32);
    let b = ma.push(2.5f32);
    let c = ma.push(0.5f32);
    assert!(close(a, 1.5, 1e-6), "first sample: expected 1.5, got {a}");
    assert!(close(b, 2.0, 1e-6), "expected (1.5+2.5)/2 = 2.0, got {b}");
    assert!(close(c, 1.5, 1e-6), "window 2: expected (2.5+0.5)/2 = 1.5, got {c}");
    let mut one = MovingAverage::new(1);
    one.push(9.0f32);
    assert!(close(one.push(3.0f32), 3.0, 1e-6), "a window of 1 passes samples straight through");
}

#[test]
#[should_panic]
fn moving_average_with_zero_window_panics() {
    let _ma: MovingAverage<i32> = MovingAverage::new(0);
}

#[test]
fn exp_filter_accepts_i32_and_f32_samples() {
    let mut f = ExpFilter::new(0.5);
    assert_eq!(f.value(), None, "no state before the first sample");
    assert!(close(f.update(10i32), 10.0, 1e-9), "the first sample initializes the state");
    assert!(close(f.update(20i32), 15.0, 1e-9), "10 + 0.5·(20 − 10) = 15");
    assert!(close(f.update(25.0f32), 20.0, 1e-9), "15 + 0.5·(25 − 15) = 20, now with an f32 sample");
    assert_eq!(f.value(), Some(20.0));
}

#[test]
fn filters_smooth_a_noisy_pressure_step() {
    // 400 samples of a pressure sensor (kPa, f32) with a step at sample 100
    let mut rng = Lcg(2024);
    let raw: Vec<f32> = (0..400)
        .map(|i| (if i < 100 { 100.0 } else { 120.0 }) + 4.0 * rng.next())
        .collect();
    let mut ma = MovingAverage::new(16);
    let mut ema = ExpFilter::new(0.1);
    let mut out_ma = Vec::new();
    let mut out_ema = Vec::new();
    for &x in &raw {
        out_ma.push(ma.push(x));
        out_ema.push(ema.update(x));
    }
    let raw64: Vec<f64> = raw.iter().map(|&x| x as f64).collect();
    viz(
        "1_filters",
        format!(
            r#"{{"kind":"plot","title":"Pressure step through MovingAverage<f32>(16) and ExpFilter(α = 0.1)","xLabel":"sample","yLabel":"kPa","series":[{{"name":"raw","data":[{}]}},{{"name":"moving average","data":[{}]}},{{"name":"exponential","data":[{}]}}]}}"#,
            join(&raw64),
            join(&out_ma),
            join(&out_ema)
        ),
    );
    let spread = |v: &[f64]| {
        let m = v.iter().sum::<f64>() / v.len() as f64;
        (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len() as f64).sqrt()
    };
    let (s_raw, s_ma, s_ema) = (spread(&raw64[200..]), spread(&out_ma[200..]), spread(&out_ema[200..]));
    assert!(s_ma < s_raw / 2.5, "moving average should cut the noise: raw σ={s_raw:.2}, filtered σ={s_ma:.2}");
    assert!(s_ema < s_raw / 2.0, "exp filter should cut the noise: raw σ={s_raw:.2}, filtered σ={s_ema:.2}");
    let end = out_ma[399];
    assert!(close(end, 120.0, 1.0), "after the step the average should settle at ~120 kPa, got {end:.2}");
}

#[test]
fn reading_works_for_any_type() {
    let r = Reading::new(2048i32, 1500);
    assert_eq!((r.value, r.timestamp_ms), (2048, 1500));
    let frame = Reading::new([0xAAu8, 0x02, 0x10], 7);
    assert_eq!(frame.value, [0xAA, 0x02, 0x10], "new() must not require numeric bounds");
    let status = Reading::new("sensor ok", 9);
    assert_eq!(status.value, "sensor ok");
}

#[test]
fn reading_rate_per_second() {
    let a = Reading::new(1000i32, 0);
    let b = Reading::new(1500i32, 250);
    assert!(close(a.rate_per_s(&b), 2000.0, 1e-9), "500 counts in 250 ms = 2000 counts/s, got {}", a.rate_per_s(&b));
    let t0 = Reading::new(36.5f32, 10_000);
    let t1 = Reading::new(36.0f32, 70_000);
    let r = t0.rate_per_s(&t1);
    assert!(close(r, -0.5 / 60.0, 1e-6), "−0.5 °C over 60 s, got {r}");
    assert_eq!(b.rate_per_s(&a), 0.0, "`later` is earlier: return 0.0");
    assert_eq!(a.rate_per_s(&a), 0.0, "zero Δt must not divide by zero");
}

#[test]
fn reading_f32_converts_to_millivolts() {
    let v = Reading::new(3.3f32, 42);
    assert_eq!(v.to_millivolts(), Reading::new(3300i32, 42), "3.3 V = 3300 mV (watch float rounding!)");
    assert_eq!(Reading::new(0.0012f32, 1).to_millivolts().value, 1, "1.2 mV rounds to 1");
    assert_eq!(Reading::new(0.0018f32, 1).to_millivolts().value, 2, "1.8 mV rounds to 2");
    assert_eq!(Reading::new(-0.25f32, 1).to_millivolts().value, -250);
}
