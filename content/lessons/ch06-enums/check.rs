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

#[test]
fn alarm_codes_decode_to_variants() {
    assert_eq!(alarm_from_code(1), Some(AlarmKind::Occlusion));
    assert_eq!(alarm_from_code(2), Some(AlarmKind::AirInLine));
    assert_eq!(alarm_from_code(3), Some(AlarmKind::DoorOpen));
    assert_eq!(alarm_from_code(4), Some(AlarmKind::LowBattery));
}

#[test]
fn unknown_alarm_codes_are_none() {
    for code in [0u8, 5, 7, 0x80, 255] {
        assert_eq!(alarm_from_code(code), None, "code {code} is not a defined alarm: return None, never guess");
    }
}

#[test]
fn start_infusion_validates_the_rate() {
    assert_eq!(start_infusion(125.0), Some(PumpState::Infusing { rate_ml_h: 125.0 }));
    assert_eq!(start_infusion(MIN_RATE_ML_H), Some(PumpState::Infusing { rate_ml_h: 0.1 }), "the limits themselves are allowed");
    assert_eq!(start_infusion(MAX_RATE_ML_H), Some(PumpState::Infusing { rate_ml_h: 1200.0 }));
    assert_eq!(start_infusion(0.0), None, "0 ml/h is not an infusion");
    assert_eq!(start_infusion(-5.0), None, "negative rates are rejected");
    assert_eq!(start_infusion(1500.0), None, "above the pump's maximum rate");
    assert_eq!(start_infusion(f32::NAN), None, "NaN must never start the motor");
}

#[test]
fn alarm_method_returns_the_kind_only_in_alarm() {
    assert_eq!(PumpState::Alarm(AlarmKind::AirInLine).alarm(), Some(AlarmKind::AirInLine));
    assert_eq!(PumpState::Alarm(AlarmKind::Occlusion).alarm(), Some(AlarmKind::Occlusion));
    assert_eq!(PumpState::Idle.alarm(), None);
    assert_eq!(PumpState::Priming { remaining_ml: 2.0 }.alarm(), None);
    assert_eq!(PumpState::Infusing { rate_ml_h: 50.0 }.alarm(), None);
}

#[test]
fn only_infusing_delivers_volume() {
    let s = PumpState::Infusing { rate_ml_h: 360.0 };
    let v = s.delivered_ml(10.0);
    assert!((v - 1.0).abs() < 1e-5, "360 ml/h for 10 s = 1 ml, got {v}");
    assert_eq!(PumpState::Priming { remaining_ml: 2.0 }.delivered_ml(10.0), 0.0, "priming fluid goes to waste, not to the patient");
    assert_eq!(PumpState::Idle.delivered_ml(10.0), 0.0);
    assert_eq!(PumpState::Alarm(AlarmKind::DoorOpen).delivered_ml(10.0), 0.0, "an alarm stops delivery");
}

#[test]
fn accept_reading_holds_the_last_valid_value() {
    assert_eq!(accept_reading(None, 35.0), Some(35.0), "first good reading");
    assert_eq!(accept_reading(Some(35.0), 36.5), Some(36.5), "a new good reading replaces the old one");
    assert_eq!(accept_reading(Some(36.5), f32::NAN), Some(36.5), "NaN (sensor fault) keeps the last good value");
    assert_eq!(accept_reading(Some(36.5), -3.0), Some(36.5), "below the sensor range");
    assert_eq!(accept_reading(Some(36.5), 250.0), Some(36.5), "above the sensor range (open wire)");
    assert_eq!(accept_reading(None, f32::INFINITY), None, "no good reading yet: stay None");
    assert_eq!(accept_reading(None, 0.0), Some(0.0), "0 kPa is inside the range");
    assert_eq!(accept_reading(None, 200.0), Some(200.0), "200 kPa is inside the range");
}

#[test]
fn pressure_text_shows_dashes_without_data() {
    assert_eq!(pressure_text(Some(42.46)), "42.5 kPa");
    assert_eq!(pressure_text(Some(0.0)), "0.0 kPa");
    assert_eq!(pressure_text(None), "--- kPa", "never display a made-up number");
}

#[test]
fn filter_rides_through_sensor_glitches() {
    // line pressure: dropout at start, a slow occlusion build-up, and glitches
    let mut rng = Lcg(3);
    let (mut raw, mut held) = (Vec::new(), Vec::new());
    let mut last: Option<f32> = None;
    let mut nones = 0;
    for k in 0..200 {
        let true_p = 30.0 + if k > 120 { (k - 120) as f32 * 0.8 } else { 0.0 } + 2.0 * rng.next();
        let r = match k {
            0..=9 => f32::NAN,                // sensor still warming up
            50 | 51 | 52 => 999.0,            // ADC saturated
            90 => -40.0,                      // cable glitch
            140..=145 => f32::NAN,            // dropout
            _ => true_p,
        };
        last = accept_reading(last, r);
        if last.is_none() {
            nones += 1;
        }
        raw.push(if r.is_finite() { r.clamp(-10.0, 120.0) } else { -10.0 });
        held.push(last.unwrap_or(-10.0));
    }
    viz(
        "1_pressure",
        format!(
            r#"{{"kind":"plot","title":"Line pressure: raw sensor vs your hold-last-valid filter","xLabel":"sample (100 ms)","yLabel":"kPa (−10 = no value)","series":[{{"name":"raw (clipped for display)","data":[{}]}},{{"name":"accepted (Option)","data":[{}],"step":true}}]}}"#,
            join(&raw),
            join(&held)
        ),
    );
    assert_eq!(nones, 10, "the first 10 samples are NaN, so the filter must be None exactly 10 times");
    assert!(held[10..].iter().all(|&p| (0.0..=200.0).contains(&p)), "after the first good reading every value must be a valid pressure");
    assert!((held[52] - held[49]).abs() < 1e-6, "during the 999 kPa spike the value from before the spike is held");
}
