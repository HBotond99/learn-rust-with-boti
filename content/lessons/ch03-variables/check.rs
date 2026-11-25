use task::*;

/// The learner's source, with `//` comments stripped, for "did you use the concept" checks.
fn source() -> String {
    include_str!("../src/lib.rs")
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

fn viz(name: &str, json: String) {
    if let Ok(dir) = std::env::var("VIZ_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")), json);
    }
}

#[test]
fn timer_frequency_is_16_mhz() {
    assert_eq!(TIMER_FREQ_HZ, 16_000_000, "TIMER_FREQ_HZ should be 16 MHz");
}

#[test]
fn ticks_per_ms_is_derived_from_timer_frequency() {
    assert_eq!(TICKS_PER_MS, 16_000);
    let src: String = source().split_whitespace().collect();
    assert!(
        src.contains("TICKS_PER_MS:u32=TIMER_FREQ_HZ"),
        "compute TICKS_PER_MS from TIMER_FREQ_HZ instead of typing the number"
    );
}

#[test]
fn stepper_integrates_steps() {
    assert_eq!(integrate_steps(0, 25), 0);
    assert_eq!(integrate_steps(200, 25), 5_000, "200 steps of 25 µm should be 5000 µm");
    let pos: Vec<String> = (0..=40).map(|k| integrate_steps(k, 25).to_string()).collect();
    viz(
        "1_stepper",
        format!(
            r#"{{"kind":"plot","title":"Stepper stage position (your integrate_steps)","xLabel":"step count","series":[{{"name":"position µm","data":[{}],"step":true}}]}}"#,
            pos.join(",")
        ),
    );
}

#[test]
fn ticks_convert_to_milliseconds() {
    assert_eq!(ticks_to_ms(16_000), 1);
    assert_eq!(ticks_to_ms(48_000_000), 3_000);
    assert_eq!(ticks_to_ms(15_999), 0, "integer division rounds down");
}

#[test]
fn sensor_conversion_is_correct() {
    assert_eq!(sensor_to_celsius(2650), 21);
    assert_eq!(sensor_to_celsius(500), 0);
    assert_eq!(sensor_to_celsius(4250), 37, "body temperature check");
}

#[test]
fn sensor_conversion_uses_shadowing() {
    let src = source();
    let body = src.split("fn sensor_to_celsius").nth(1).unwrap_or("");
    let lets = body.matches("let t").count();
    assert!(lets >= 3, "use shadowing: expected at least 3 `let t = ...` lines, found {lets}");
    assert!(!body.contains("let mut"), "solve it with shadowing, not `let mut`");
}
