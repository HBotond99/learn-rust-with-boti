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

/// Synthetic PPG: 100 Hz, 3 s, 80 bpm, systolic peak + dicrotic bump + noise
fn ppg() -> [f32; 300] {
    let mut s = [0.0f32; 300];
    let mut rng = Lcg(42);
    let f = 80.0 / 60.0;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / 100.0;
        let phase = (t * f).fract();
        let g = |mu: f32, sigma: f32| (-((phase - mu) * (phase - mu)) / (2.0 * sigma * sigma)).exp();
        *v = 0.1 + g(0.15, 0.06) + 0.35 * g(0.45, 0.05) + 0.1 * rng.next();
    }
    s
}

#[test]
fn clamp_inside_range_is_unchanged() {
    assert_eq!(clamp_percent(0), 0);
    assert_eq!(clamp_percent(42), 42);
    assert_eq!(clamp_percent(100), 100);
}

#[test]
fn clamp_saturates_outside_range() {
    assert_eq!(clamp_percent(-25), 0, "negative requests clamp to 0 %");
    assert_eq!(clamp_percent(250), 100, "requests above 100 clamp to 100 %");
    assert_eq!(clamp_percent(i32::MAX), 100);
    assert_eq!(clamp_percent(i32::MIN), 0);
}

#[test]
fn heater_switches_on_when_cold_and_off_when_warm() {
    assert!(heater_command(19.0, 21.0, 1.0, false), "19 °C is below 20.5 °C → heat");
    assert!(!heater_command(23.0, 21.0, 1.0, true), "23 °C is above 21.5 °C → stop");
}

#[test]
fn heater_keeps_state_inside_band() {
    assert!(heater_command(21.2, 21.0, 1.0, true), "inside the band: stay on");
    assert!(!heater_command(21.2, 21.0, 1.0, false), "inside the band: stay off");
    assert!(heater_command(20.5, 21.0, 1.0, true), "exactly on the edge: keep state");
    assert!(!heater_command(20.5, 21.0, 1.0, false), "exactly on the edge: keep state");
}

#[test]
fn heater_controls_a_simulated_room() {
    // first-order thermal model, noisy sensor
    let mut rng = Lcg(7);
    let (mut t, mut on, mut switches) = (16.0f32, false, 0);
    let mut temps = Vec::new();
    let mut heater = Vec::new();
    for _ in 0..500 {
        let measured = t + 0.3 * rng.next();
        let next = heater_command(measured, 21.0, 1.0, on);
        if next != on {
            switches += 1;
        }
        on = next;
        t += if on { 0.09 } else { 0.0 } - 0.004 * (t - 12.0);
        temps.push(measured);
        heater.push(if on { 18.0 } else { 17.0 });
    }
    viz(
        "1_room",
        format!(
            r#"{{"kind":"plot","title":"Room simulated with your heater_command() — {switches} relay switches","xLabel":"time (samples)","series":[{{"name":"temperature °C","data":[{}]}},{{"name":"heater on/off","data":[{}],"step":true}}],"hlines":[{{"y":21.5,"label":"off"}},{{"y":20.5,"label":"on"}}]}}"#,
            join(&temps),
            join(&heater)
        ),
    );
    let last = &temps[300..];
    let avg: f32 = last.iter().sum::<f32>() / last.len() as f32;
    assert!((avg - 21.0).abs() < 0.8, "room should settle near 21 °C, got {avg:.2}");
    assert!(switches < 30, "relay switched {switches} times — is the hysteresis working?");
}

#[test]
fn beats_counted_with_hysteresis() {
    // a noisy crossing: rises above high, dips (but not below low), rises again
    let mut s = [0.0f32; 300];
    s[10] = 0.7;
    s[11] = 0.55;
    s[12] = 0.65;
    s[13] = 0.1;
    assert_eq!(count_beats(s, 0.6, 0.2), 1, "one beat with a noisy peak must be counted once");
    s[50] = 0.9;
    assert_eq!(count_beats(s, 0.6, 0.2), 2);
}

#[test]
fn beats_counted_in_ppg_signal() {
    let signal = ppg();
    let beats = count_beats(signal, 0.6, 0.25);
    viz(
        "2_ppg",
        format!(
            r#"{{"kind":"plot","title":"PPG, 100 Hz — your detector counted {beats} beats","xLabel":"sample (10 ms)","series":[{{"name":"PPG (a.u.)","data":[{}]}}],"hlines":[{{"y":0.6,"label":"high"}},{{"y":0.25,"label":"low"}}]}}"#,
            join(&signal)
        ),
    );
    assert_eq!(beats, 4, "3 s at 80 bpm contains 4 beats");
}

#[test]
fn heart_rate_from_beats() {
    assert_eq!(heart_rate_bpm(4, 3), 80);
    assert_eq!(heart_rate_bpm(72, 60), 72);
    assert_eq!(heart_rate_bpm(10, 0), 0, "zero duration must not divide by zero");
}
