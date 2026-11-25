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

#[test]
fn mock_pin_records_every_write() {
    let mut p = MockPin::new();
    assert!(!p.is_set_high(), "a new MockPin starts low");
    p.set_high();
    assert!(p.is_set_high(), "set_high() must make is_set_high() true");
    p.set_high();
    p.set_low();
    assert!(!p.is_set_high(), "set_low() must make is_set_high() false");
    assert_eq!(p.log, vec![true, true, false], "every write is logged, even a repeated one");
}

#[test]
fn active_low_inverts_the_physical_pin() {
    let mut led = ActiveLow::new(MockPin::new());
    led.set_high();
    assert!(led.is_set_high(), "logically on after set_high()");
    led.set_low();
    assert!(!led.is_set_high(), "logically off after set_low()");
    let raw = led.into_inner();
    assert_eq!(
        raw.log,
        vec![false, true],
        "logical on → physical LOW, logical off → physical HIGH (active-low LED on GPIO8)"
    );
}

#[test]
fn heartbeat_has_two_beats_per_second() {
    assert!(heartbeat_pattern(0), "on at the start of a period");
    assert!(heartbeat_pattern(99), "still on at 99 ms");
    assert!(!heartbeat_pattern(100), "off from 100 ms");
    assert!(!heartbeat_pattern(199));
    assert!(heartbeat_pattern(200), "second beat starts at 200 ms");
    assert!(heartbeat_pattern(299));
    assert!(!heartbeat_pattern(300), "off from 300 ms to the end of the period");
    assert!(!heartbeat_pattern(999));
    assert!(heartbeat_pattern(1_000), "the pattern repeats every 1000 ms");
    assert!(heartbeat_pattern(7_250), "7250 ms is 250 ms into a period: second beat");

    let mut rising = 0;
    let mut on_time = 0;
    for t in 0..3_000u32 {
        let now = heartbeat_pattern(t);
        if now {
            on_time += 1;
        }
        if t > 0 && now && !heartbeat_pattern(t - 1) {
            rising += 1;
        }
    }
    assert_eq!(rising + 1, 6, "3 s of heartbeat has 6 flashes (the first starts at t = 0)");
    assert_eq!(on_time, 600, "LED is on 200 ms per second → 20 % duty");
}

#[test]
fn blinker_starts_on_and_toggles_on_schedule() {
    let mut b = Blinker::new(MockPin::new(), 250, 750);
    assert!(b.is_on(), "a new blinker starts in the on-phase");
    assert_eq!(b.pin().log, vec![true], "new() switches the pin on exactly once");
    b.tick(249);
    assert!(b.is_on(), "still on at 249 ms");
    b.tick(1);
    assert!(!b.is_on(), "off at exactly 250 ms");
    b.tick(749);
    assert!(!b.is_on(), "still off at 999 ms");
    b.tick(1);
    assert!(b.is_on(), "back on at 1000 ms");
    assert_eq!(b.pin().log, vec![true, false, true], "one pin write per toggle");
}

#[test]
fn blinker_handles_one_big_tick() {
    let mut b = Blinker::new(MockPin::new(), 250, 750);
    b.tick(2_500);
    assert!(!b.is_on(), "at 2500 ms (500 ms into the 3rd period) the LED is off");
    assert_eq!(
        b.pin().log.len(),
        6,
        "1 write from new() + 5 toggles (250, 1000, 1250, 2000, 2250 ms); got log {:?}",
        b.pin().log
    );
    b.tick(499);
    assert!(!b.is_on(), "the leftover time was carried over: still off at 2999 ms");
    b.tick(1);
    assert!(b.is_on(), "on again at 3000 ms");
}

#[test]
fn blinker_does_not_drift_with_odd_tick_sizes() {
    // a super-loop whose iterations take an irregular 7 or 13 ms
    let mut b = Blinker::new(MockPin::new(), 100, 400);
    let mut t = 0u32;
    let mut i = 0;
    while t + 13 <= 10_000 {
        let dt = if i % 3 == 0 { 13 } else { 7 };
        b.tick(dt);
        t += dt;
        i += 1;
    }
    // finish exactly at 10 000 ms
    b.tick(10_000 - t);
    // 10 000 ms / 500 ms = 20 full periods → 40 toggles, ending at a period start (on)
    assert_eq!(
        b.pin().log.len(),
        41,
        "20 periods of 500 ms must produce 40 toggles; lost or extra toggles mean the leftover time was dropped"
    );
    assert!(b.is_on(), "10 000 ms is the start of a new period: on");
    b.tick(0);
    assert_eq!(b.pin().log.len(), 41, "tick(0) must not toggle");
}

#[test]
fn zero_durations_do_not_hang() {
    let mut b = Blinker::new(MockPin::new(), 0, 0);
    b.tick(10);
    assert_eq!(b.pin().log.len(), 11, "0 ms phases count as 1 ms: 10 toggles in 10 ms");
}

#[test]
fn heartbeat_blinker_drives_an_active_low_led() {
    // the full SuperMini picture: logic → ActiveLow → physical GPIO8
    let mut led = ActiveLow::new(MockPin::new());
    let mut logical = Vec::new();
    let mut physical = Vec::new();
    for t in (0..2_000u32).step_by(10) {
        if heartbeat_pattern(t) {
            led.set_high();
        } else {
            led.set_low();
        }
        logical.push(if led.is_set_high() { 2.2 } else { 1.2 });
        physical.push(if led.is_set_high() { 0.0 } else { 1.0 });
    }
    viz(
        "1_heartbeat",
        format!(
            r#"{{"kind":"plot","title":"Heartbeat on an active-low LED: logical state vs. the GPIO8 voltage","xLabel":"time (10 ms steps)","yLabel":"level","series":[{{"name":"logical LED on (offset)","data":[{}],"step":true}},{{"name":"GPIO8 level (1 = 3.3 V)","data":[{}],"step":true}}]}}"#,
            join(&logical),
            join(&physical)
        ),
    );
    let raw = led.into_inner();
    assert!(raw.level, "at 1990 ms the LED is off, so the active-low GPIO8 must be HIGH");

    // a 250/750 blinker over 3 s, sampled every 10 ms
    let mut b = Blinker::new(ActiveLow::new(MockPin::new()), 250, 750);
    let mut wave = Vec::new();
    for _ in 0..300 {
        wave.push(if b.pin().is_set_high() { 1.0 } else { 0.0 });
        b.tick(10);
    }
    viz(
        "2_blinker",
        format!(
            r#"{{"kind":"plot","title":"Your Blinker (250 ms on / 750 ms off) through ActiveLow: logical LED state","xLabel":"time (10 ms steps)","series":[{{"name":"LED on","data":[{}],"step":true}}]}}"#,
            join(&wave)
        ),
    );
    let on: f32 = wave.iter().sum();
    assert_eq!(on, 75.0, "25 % duty over 3 s at 10 ms resolution = 75 samples on");
}
