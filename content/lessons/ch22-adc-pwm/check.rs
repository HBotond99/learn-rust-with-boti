use task::*;

fn viz(name: &str, json: String) {
    if let Ok(dir) = std::env::var("VIZ_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")), json);
    }
}

fn join(v: &[f32]) -> String {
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

/// A measured ESP32-C3 ADC1 curve at 11 dB attenuation (raw → mV), slightly nonlinear
const CAL: [(u16, u32); 5] = [(0, 0), (500, 420), (2000, 1480), (3500, 2380), (4095, 2600)];

/// Brushed DC motor + driver: first-order, 30 rpm per % duty, τ = 0.3 s, load in rpm
struct Motor {
    rpm: f32,
}
impl Motor {
    fn step(&mut self, duty_pct: f32, load_rpm: f32, dt: f32) -> f32 {
        let target = 30.0 * duty_pct - load_rpm;
        self.rpm += (target - self.rpm) * dt / 0.3;
        if self.rpm < 0.0 {
            self.rpm = 0.0;
        }
        self.rpm
    }
}

#[test]
fn calibration_table_interpolates_linearly() {
    assert_eq!(raw_to_millivolts(500, &CAL), 420, "exactly on a table point");
    assert_eq!(raw_to_millivolts(100, &CAL), 84, "100 / 500 of the way to 420 mV");
    assert_eq!(raw_to_millivolts(1250, &CAL), 950, "halfway between 500→420 and 2000→1480");
    assert_eq!(raw_to_millivolts(2001, &CAL), 1480, "1480 + 1·900/1500 truncates to 1480");
    assert_eq!(raw_to_millivolts(3800, &CAL), 2490, "2380 + 300·220/595 = 2490.9, truncated to 2490");
}

#[test]
fn calibration_clamps_outside_the_table() {
    let t = [(100u16, 150u32), (4000, 2450)];
    assert_eq!(raw_to_millivolts(0, &t), 150, "below the first point → first value");
    assert_eq!(raw_to_millivolts(4095, &t), 2450, "above the last point → last value");
    assert_eq!(raw_to_millivolts(4095, &CAL), 2600);
    assert_eq!(raw_to_millivolts(1234, &[]), 0, "empty table → 0");
}

#[test]
fn ledc_resolution_trades_against_frequency() {
    let apb = 80_000_000;
    assert_eq!(ledc_max_duty_bits(20_000, apb), Some(11), "20 kHz: 80 MHz / 20 kHz = 4000 → 11 bits (2048 ≤ 4000 < 4096)");
    assert_eq!(ledc_max_duty_bits(25_000, apb), Some(11));
    assert_eq!(ledc_max_duty_bits(1_000, apb), Some(14), "1 kHz would allow 16 bits, but the C3's LEDC tops out at 14");
    assert_eq!(ledc_max_duty_bits(5_000_000, apb), Some(4), "5 MHz: 16 counts → 4 bits");
    assert_eq!(ledc_max_duty_bits(40_000_000, apb), Some(1), "40 MHz: only 2 counts left");
    assert_eq!(ledc_max_duty_bits(50_000_000, apb), None, "faster than clk/2: impossible");
    assert_eq!(ledc_max_duty_bits(0, apb), None, "0 Hz is not a PWM frequency");
}

#[test]
fn duty_percent_maps_to_counts() {
    assert_eq!(duty_counts(50.0, 10), 512);
    assert_eq!(duty_counts(100.0, 10), 1024, "100 % = 2^bits counts (constantly high)");
    assert_eq!(duty_counts(0.0, 11), 0);
    assert_eq!(duty_counts(33.3, 8), 85, "33.3 % of 256 = 85.2 → 85");
    assert_eq!(duty_counts(-5.0, 10), 0, "negative requests clamp to 0");
    assert_eq!(duty_counts(150.0, 11), 2048, "requests above 100 % clamp to 2^bits");
    assert_eq!(duty_counts(f32::NAN, 10), 0, "NaN must never reach the PWM peripheral");
}

#[test]
fn ema_smooths_a_noisy_potentiometer() {
    let mut f = Ema::new(0.25);
    assert_eq!(f.update(1000.0), 1000.0, "the first sample initialises the filter");
    assert!((f.update(2000.0) - 1250.0).abs() < 1e-3, "1000 + 0.25·(2000 − 1000) = 1250");

    let mut rng = Lcg(3);
    let mut raw = Vec::new();
    let mut smooth = Vec::new();
    let mut f = Ema::new(0.1);
    for i in 0..300 {
        let level = if i < 100 { 1250.0 } else { 2750.0 };
        let x = level + 200.0 * rng.next();
        raw.push(x);
        smooth.push(f.update(x));
    }
    viz(
        "1_pot",
        format!(
            r#"{{"kind":"plot","title":"Potentiometer, raw ADC counts vs. your Ema(0.1)","xLabel":"sample","yLabel":"raw counts","series":[{{"name":"raw","data":[{}]}},{{"name":"EMA","data":[{}]}}]}}"#,
            join(&raw),
            join(&smooth)
        ),
    );
    let spread = |v: &[f32]| {
        let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
        hi - lo
    };
    assert!(
        spread(&smooth[250..]) < spread(&raw[250..]) / 3.0,
        "the EMA should cut the noise band by more than 3×"
    );
    assert!((smooth[299] - 2750.0).abs() < 40.0, "after the step the EMA must settle near 2750");
}

#[test]
fn pi_output_is_proportional_plus_integral() {
    let mut pi = PiController::new(2.0, 0.5, 0.0, 100.0);
    let u = pi.update(10.0, 4.0, 0.1);
    assert!((u - 12.3).abs() < 1e-4, "kp·e + ki·∫e = 2·6 + 0.5·0.6 = 12.3, got {u}");
    let u = pi.update(10.0, 4.0, 0.1);
    assert!((u - 12.6).abs() < 1e-4, "the integral accumulates: 12 + 0.5·1.2 = 12.6, got {u}");
}

#[test]
fn pi_saturates_without_winding_up() {
    let mut pi = PiController::new(1.0, 1.0, 0.0, 100.0);
    for _ in 0..10 {
        let u = pi.update(1000.0, 0.0, 1.0);
        assert_eq!(u, 100.0, "output must clamp to out_max");
    }
    let u = pi.update(0.0, 0.0, 1.0);
    assert_eq!(
        u, 0.0,
        "while saturated the integrator must not grow; with zero error the output is then 0, got {u}"
    );
    let u = pi.update(0.0, 50.0, 1.0);
    assert_eq!(u, 0.0, "negative command clamps to out_min");
}

#[test]
fn pot_sets_motor_speed_through_pi_and_pwm() {
    let dt = 0.01;
    let bits = ledc_max_duty_bits(20_000, 80_000_000).expect("20 kHz must be possible");
    let mut rng = Lcg(11);
    let mut pot = Ema::new(0.1);
    let mut pi = PiController::new(0.03, 0.1, 0.0, 100.0);
    let mut motor = Motor { rpm: 0.0 };
    let (mut sp_v, mut rpm_v, mut duty_v) = (Vec::new(), Vec::new(), Vec::new());
    let mut rpm = 0.0;
    for i in 0..800 {
        let t = i as f32 * dt;
        let raw = if t < 2.0 { 1250.0 } else { 2750.0 } + 80.0 * rng.next();
        let mv = raw_to_millivolts(raw as u16, &CAL);
        let setpoint = pot.update(mv as f32); // 1 mV on the wiper = 1 rpm
        let duty = pi.update(setpoint, rpm, dt);
        assert!((0.0..=100.0).contains(&duty), "duty {duty} out of range at t = {t:.2} s");
        let counts = duty_counts(duty, bits);
        assert!(counts <= 1 << bits, "LEDC counts {counts} exceed 2^{bits}");
        let load = if t >= 5.0 { 500.0 } else { 0.0 }; // someone grabs the shaft
        rpm = motor.step(counts as f32 * 100.0 / (1 << bits) as f32, load, dt);
        if i % 2 == 0 {
            sp_v.push(setpoint);
            rpm_v.push(rpm);
            duty_v.push(duty * 20.0);
        }
    }
    viz(
        "2_motor",
        format!(
            r#"{{"kind":"plot","title":"Pot → ADC → EMA → PI → LEDC (20 kHz, {bits} bit) → motor; load step at 5 s","xLabel":"time (20 ms steps)","yLabel":"rpm","series":[{{"name":"setpoint (rpm)","data":[{}]}},{{"name":"speed (rpm)","data":[{}]}},{{"name":"duty % ×20","data":[{}],"step":true}}]}}"#,
            join(&sp_v),
            join(&rpm_v),
            join(&duty_v)
        ),
    );
    let avg = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
    let low = avg(&rpm_v[75..100]);
    assert!((low - 950.0).abs() < 30.0, "speed should settle near 950 rpm before 2 s, got {low:.0}");
    let high = avg(&rpm_v[350..400]);
    assert!(
        (high - 1930.0).abs() < 40.0,
        "with the load applied, the integral term must still bring speed back to ~1930 rpm, got {high:.0}"
    );
}

#[test]
fn anti_windup_recovers_quickly_after_saturation() {
    let dt = 0.01;
    let mut pi = PiController::new(0.03, 0.1, 0.0, 100.0);
    let mut motor = Motor { rpm: 0.0 };
    let mut rpm = 0.0;
    let mut trace = Vec::new();
    for i in 0..600 {
        let setpoint = if i < 300 { 5_000.0 } else { 1_000.0 }; // first ask for the impossible
        let duty = pi.update(setpoint, rpm, dt);
        rpm = motor.step(duty, 0.0, dt);
        trace.push(rpm);
    }
    viz(
        "3_windup",
        format!(
            r#"{{"kind":"plot","title":"Setpoint 5000 rpm (unreachable) for 3 s, then 1000 rpm","xLabel":"time (10 ms steps)","yLabel":"rpm","series":[{{"name":"speed","data":[{}]}}],"hlines":[{{"y":1000,"label":"new setpoint"}}]}}"#,
            join(&trace)
        ),
    );
    assert!(trace[299] > 2_900.0, "the motor should be flat out (≈3000 rpm) while saturated");
    let after = trace[450];
    assert!(
        (after - 1_000.0).abs() < 100.0,
        "1.5 s after the step down the speed should be near 1000 rpm, got {after:.0}: is the integrator winding up?"
    );
}
