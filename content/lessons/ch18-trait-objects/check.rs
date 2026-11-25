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

/// A third-party plug-in, defined outside your crate: a flow sensor for an infusion line.
struct FlowSensor {
    ml_per_min: f32,
    reads: u32,
}

impl Sensor for FlowSensor {
    fn name(&self) -> &str {
        "infusion_flow"
    }
    fn read(&mut self) -> f32 {
        self.reads += 1;
        self.ml_per_min
    }
    fn unit(&self) -> &str {
        "mL/min"
    }
}

/// A PPG photodiode whose value changes over time (plug-in defined in the test).
struct PpgSensor {
    t: u32,
}

impl Sensor for PpgSensor {
    fn name(&self) -> &str {
        "ppg"
    }
    fn read(&mut self) -> f32 {
        self.t += 1;
        let phase = (self.t as f32 * 0.05).fract();
        1.0 + 0.5 * (-(phase - 0.2) * (phase - 0.2) / 0.005).exp()
    }
}

#[test]
fn thermistor_reads_then_drifts() {
    let mut t = Thermistor { name: "t_core".into(), celsius: 37.0, drift_per_read: 0.25 };
    assert_eq!(t.name(), "t_core");
    assert_eq!(t.unit(), "°C", "Thermistor overrides the default unit");
    assert_eq!(t.read(), 37.0, "first read returns the starting temperature");
    assert_eq!(t.read(), 37.25, "then it drifts by drift_per_read per read");
    assert_eq!(t.celsius, 37.5);
}

#[test]
fn photodiode_uses_the_default_unit() {
    let mut p = Photodiode { name: "pd0".into(), volts: 0.82 };
    assert_eq!(p.name(), "pd0");
    assert_eq!(p.read(), 0.82);
    assert_eq!(p.unit(), "V", "Photodiode keeps the trait's default unit()");
}

#[test]
fn config_builds_the_right_sensor_at_runtime() {
    let mut t = sensor_from_config("thermistor", "t_skin").expect("\"thermistor\" is a known kind");
    assert_eq!((t.name(), t.unit()), ("t_skin", "°C"));
    assert_eq!(t.read(), 25.0, "a configured thermistor starts at 25.0 °C");
    assert_eq!(t.read(), 25.0, "with no drift");

    let mut p = sensor_from_config("photodiode", "spo2_red").expect("\"photodiode\" is a known kind");
    assert_eq!((p.name(), p.unit()), ("spo2_red", "V"));
    assert_eq!(p.read(), 1.2, "a configured photodiode reads 1.2 V");

    assert!(sensor_from_config("lidar", "x").is_none(), "unknown kinds → None");
    assert!(sensor_from_config("Thermistor", "x").is_none(), "kinds are case-sensitive");
}

#[test]
fn poll_all_reads_a_mixed_bus_including_plugins() {
    let mut bus: Vec<Box<dyn Sensor>> = vec![
        Box::new(Thermistor { name: "t_core".into(), celsius: 37.0, drift_per_read: 0.5 }),
        Box::new(Photodiode { name: "ppg_led".into(), volts: 1.234 }),
        Box::new(FlowSensor { ml_per_min: 2.5, reads: 0 }),
    ];
    assert_eq!(
        poll_all(&mut bus),
        vec!["t_core: 37.0 °C", "ppg_led: 1.2 V", "infusion_flow: 2.5 mL/min"],
        "format is \"name: value unit\" with one decimal, in bus order"
    );
    assert_eq!(poll_all(&mut bus)[0], "t_core: 37.5 °C", "each poll calls read() once (the thermistor drifted)");
    assert!(poll_all(&mut []).is_empty(), "an empty bus gives no lines");
}

#[test]
fn average_works_with_static_and_dynamic_dispatch() {
    let mut t = Thermistor { name: "t".into(), celsius: 20.0, drift_per_read: 1.0 };
    let avg = average_reading(&mut t, 5);
    assert!((avg - 22.0).abs() < 1e-5, "reads 20, 21, 22, 23, 24 → 22.0, got {avg}");

    let mut bus: Vec<Box<dyn Sensor>> = vec![Box::new(FlowSensor { ml_per_min: 4.0, reads: 0 })];
    let avg = average_reading(bus[0].as_mut(), 3);
    assert!((avg - 4.0).abs() < 1e-5, "average_reading must accept a &mut dyn Sensor too, got {avg}");

    let mut p = Photodiode { name: "p".into(), volts: 3.3 };
    assert_eq!(average_reading(&mut p, 0), 0.0, "n = 0 → 0.0 (no division by zero)");
}

#[test]
fn polling_loop_over_time() {
    let mut bus: Vec<Box<dyn Sensor>> = vec![
        Box::new(PpgSensor { t: 0 }),
        Box::new(Thermistor { name: "t_peltier".into(), celsius: 1.2, drift_per_read: 0.004 }), // cooled sample stage, warming up
    ];
    let mut series: Vec<Vec<f32>> = vec![Vec::new(), Vec::new()];
    for _ in 0..120 {
        for (i, line) in poll_all(&mut bus).iter().enumerate() {
            let value: f32 = line.split(' ').nth(1).and_then(|v| v.parse().ok()).unwrap_or(f32::NAN);
            series[i].push(value);
        }
    }
    viz(
        "1_bus",
        format!(
            r#"{{"kind":"plot","title":"Your poll_all() over 120 cycles of a Vec<Box<dyn Sensor>>","xLabel":"poll cycle","series":[{{"name":"ppg (V)","data":[{}]}},{{"name":"t_peltier (°C)","data":[{}]}}]}}"#,
            join(&series[0]),
            join(&series[1])
        ),
    );
    assert!(series[0].iter().all(|v| v.is_finite()), "every line must be \"name: value unit\" with a parseable value");
    assert_eq!(series[1][0], 1.2);
    assert!((series[1][119] - 1.7).abs() < 0.051, "thermistor drifted 119 × 0.004 ≈ 0.48");
}

#[test]
fn recorder_follows_the_normal_workflow() {
    let mut r = Recorder::new();
    assert_eq!(r.state_name(), "Idle", "a new recorder is Idle");
    assert!(!r.is_recording());
    r.handle(Event::Start);
    assert_eq!(r.state_name(), "Recording", "Idle --Start--> Recording");
    assert!(r.is_recording(), "Recording overrides is_recording() → true");
    r.handle(Event::Stop);
    assert_eq!(r.state_name(), "Review", "Recording --Stop--> Review");
    assert!(!r.is_recording());
    r.handle(Event::Export);
    assert_eq!(r.state_name(), "Idle", "Review --Export--> Idle");
}

#[test]
fn recorder_ignores_events_that_make_no_sense() {
    let mut r = Recorder::new();
    for e in [Event::Stop, Event::Export, Event::Discard] {
        r.handle(e);
        assert_eq!(r.state_name(), "Idle", "Idle ignores {e:?}");
    }
    r.handle(Event::Start);
    for e in [Event::Start, Event::Export] {
        r.handle(e);
        assert_eq!(r.state_name(), "Recording", "Recording ignores {e:?}");
    }
    r.handle(Event::Stop);
    for e in [Event::Start, Event::Stop] {
        r.handle(e);
        assert_eq!(r.state_name(), "Review", "Review ignores {e:?}: export or discard first");
    }
}

#[test]
fn recorder_discard_returns_to_idle() {
    let mut r = Recorder::new();
    r.handle(Event::Start);
    r.handle(Event::Discard);
    assert_eq!(r.state_name(), "Idle", "Recording --Discard--> Idle");
    r.handle(Event::Start);
    r.handle(Event::Stop);
    r.handle(Event::Discard);
    assert_eq!(r.state_name(), "Idle", "Review --Discard--> Idle");
    r.handle(Event::Start);
    assert!(r.is_recording(), "a new recording can start after discarding");
}
