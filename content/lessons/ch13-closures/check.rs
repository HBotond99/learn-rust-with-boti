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

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// NTC thermistor divider: measured (ADC millivolts, °C) calibration points
fn ntc_points() -> Vec<(f32, f32)> {
    vec![(500.0, 80.0), (1000.0, 55.0), (1650.0, 25.0), (2300.0, 5.0), (2800.0, -10.0)]
}

#[test]
fn linear_block_applies_gain_and_offset() {
    let to_volts = make_linear(0.5, -0.25);
    assert!(close(to_volts(2.0), 0.75), "0.5 * 2.0 - 0.25 = 0.75, got {}", to_volts(2.0));
    assert!(close(to_volts(0.0), -0.25), "x = 0 must give the offset, got {}", to_volts(0.0));
    let a = make_linear(2.0, 0.0);
    let b = make_linear(-1.0, 10.0);
    assert!(close(a(3.0), 6.0) && close(b(3.0), 7.0), "two closures must keep their own gain/offset");
}

#[test]
fn deadband_ignores_small_errors() {
    let db = make_deadband(0.5);
    assert_eq!(db(0.0), 0.0);
    assert_eq!(db(0.3), 0.0, "0.3 is inside ±0.5 → 0");
    assert_eq!(db(-0.5), 0.0, "exactly on the edge is still inside the band");
    assert!(close(db(2.0), 1.5), "outside the band the line is shifted: 2.0 - 0.5 = 1.5, got {}", db(2.0));
    assert!(close(db(-1.0), -0.5), "-1.0 + 0.5 = -0.5, got {}", db(-1.0));
    assert!(db(0.5001) >= 0.0 && db(0.5001) < 0.01, "the deadband must be continuous (no jump at the edge)");
}

#[test]
fn compose_runs_f_first_then_g() {
    let double = make_linear(2.0, 0.0);
    let plus_one = make_linear(1.0, 1.0);
    let chain = compose(double, plus_one);
    assert!(
        close(chain(3.0), 7.0),
        "compose(double, plus_one)(3) must be plus_one(double(3)) = 7, got {} (8 means g ran first)",
        chain(3.0)
    );
    // plain functions are Fn too
    let mag = compose(f32::abs, f32::sqrt);
    assert!(close(mag(-16.0), 4.0), "compose(abs, sqrt)(-16) = 4, got {}", mag(-16.0));
}

#[test]
fn lookup_interpolates_calibration_points() {
    let ntc = make_lookup(ntc_points());
    assert!(close(ntc(1000.0), 55.0), "exactly on a point: 1000 mV → 55 °C, got {}", ntc(1000.0));
    assert!(close(ntc(750.0), 67.5), "half-way between 500 and 1000 mV → 67.5 °C, got {}", ntc(750.0));
    assert!(close(ntc(1975.0), 15.0), "half-way between 1650 and 2300 mV → 15 °C, got {}", ntc(1975.0));
    assert!(close(ntc(100.0), 80.0), "below the table: clamp to the first point (80 °C), got {}", ntc(100.0));
    assert!(close(ntc(3300.0), -10.0), "above the table: clamp to the last point (-10 °C), got {}", ntc(3300.0));
    let empty = make_lookup(Vec::new());
    assert_eq!(empty(1.0), 0.0, "an empty table returns 0.0");
}

#[test]
fn composed_chain_gives_heater_command() {
    // ADC mV → °C → error to 25 °C setpoint → deadband ±1 K → gain 4 %/K
    let to_temp = make_lookup(ntc_points());
    let error = make_linear(-1.0, 25.0);
    let chain = compose(compose(compose(to_temp, error), make_deadband(1.0)), make_linear(4.0, 0.0));

    let inputs: Vec<f32> = (0..=100).map(|i| i as f32 * 33.0).collect();
    let temp_curve = make_lookup(ntc_points());
    let temps: Vec<f32> = inputs.iter().map(|&mv| temp_curve(mv)).collect();
    let command: Vec<f32> = inputs.iter().map(|&mv| chain(mv)).collect();
    viz(
        "1_transfer",
        format!(
            r#"{{"kind":"plot","title":"Your composed chain: ADC mV → °C → error → deadband → gain","xLabel":"ADC input (0 … 3300 mV)","series":[{{"name":"temperature °C (lookup)","data":[{}]}},{{"name":"heater command %","data":[{}]}}],"hlines":[{{"y":25,"label":"setpoint"}}]}}"#,
            join(&temps),
            join(&command)
        ),
    );

    assert!(close(chain(1650.0), 0.0), "at 25 °C the error is 0 → command 0, got {}", chain(1650.0));
    // 2300 mV → 5 °C → error 20 K → deadband 19 → ×4 = 76
    assert!(close(chain(2300.0), 76.0), "2300 mV = 5 °C should give 76 %, got {}", chain(2300.0));
    // 1000 mV → 55 °C → error -30 K → -29 → -116
    assert!(close(chain(1000.0), -116.0), "1000 mV = 55 °C should give -116 %, got {}", chain(1000.0));
}

#[test]
fn boxed_transfer_functions_can_live_in_one_vec() {
    // a gain schedule: the operating point picks which controller runs
    let schedule: Vec<Box<dyn Fn(f32) -> f32>> = vec![
        Box::new(make_linear(4.0, 0.0)),
        Box::new(make_deadband(1.0)),
        make_lookup(vec![(0.0, 0.0), (10.0, 100.0)]),
    ];
    let outs: Vec<f32> = schedule.iter().map(|f| f(2.0)).collect();
    assert!(close(outs[0], 8.0) && close(outs[1], 1.0) && close(outs[2], 20.0), "got {outs:?}, expected [8, 1, 20]");
}

#[test]
fn apply_all_calls_an_fnmut_counter() {
    let samples = [0.2, 1.4, -0.7, -2.0, 0.9, 1.0, 3.3];
    let mut clipped = 0;
    let out = apply_all(&samples, |x| {
        if x.abs() > 1.0 {
            clipped += 1;
        }
        x.clamp(-1.0, 1.0)
    });
    assert_eq!(out, vec![0.2, 1.0, -0.7, -1.0, 0.9, 1.0, 1.0], "every sample must be clamped, in order");
    assert_eq!(clipped, 3, "the closure must be called once per sample (3 samples exceed ±1)");
    assert!(apply_all(&[], |x| x).is_empty());
}

#[test]
fn frame_counters_count_independently_and_wrap() {
    let mut uart = make_frame_counter(10);
    let mut radio = make_frame_counter(u32::MAX - 1);
    assert_eq!(uart(), 10, "the first call returns start");
    assert_eq!(uart(), 11);
    assert_eq!(radio(), u32::MAX - 1);
    assert_eq!(radio(), u32::MAX);
    assert_eq!(radio(), 0, "sequence numbers wrap around to 0");
    assert_eq!(uart(), 12, "each counter owns its own state");
}
