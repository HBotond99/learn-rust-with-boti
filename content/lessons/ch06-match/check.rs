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

fn run(mut s: PumpState, events: &[Event]) -> PumpState {
    for &e in events {
        s = next(s, e);
    }
    s
}

const TICK: Event = Event::Tick { dt_s: 1.0 };
/// 3 s at 1200 ml/h = exactly 1 ml
const TICK3: Event = Event::Tick { dt_s: 3.0 };

/// Idle → primed → infusing at 1200 ml/h (1 ml per 3 s tick) with 5 ml to go
fn infusing() -> PumpState {
    run(PumpState::Idle, &[Event::Prime, TICK, TICK, TICK, TICK, Event::Start { rate_ml_h: 1200.0, vtbi_ml: 5.0 }])
}

#[test]
fn priming_pushes_two_ml_in_four_seconds() {
    let mut s = next(PumpState::Idle, Event::Prime);
    assert_eq!(s, PumpState::Priming { remaining_ml: 2.0 }, "Prime in Idle starts priming PRIME_VOLUME_ML");
    for left in [1.5, 1.0, 0.5] {
        s = next(s, TICK);
        assert_eq!(s, PumpState::Priming { remaining_ml: left }, "each 1 s tick primes 0.5 ml");
    }
    s = next(s, TICK);
    assert_eq!(s, PumpState::Ready, "remaining ≤ 0 → Ready");
    assert_eq!(next(PumpState::Ready, Event::Prime), PumpState::Ready, "Prime only works from Idle");
}

#[test]
fn start_requires_a_primed_line_and_a_valid_program() {
    let start = Event::Start { rate_ml_h: 125.0, vtbi_ml: 50.0 };
    assert_eq!(next(PumpState::Idle, start), PumpState::Idle, "can't start before priming");
    assert_eq!(
        next(PumpState::Ready, start),
        PumpState::Infusing { rate_ml_h: 125.0, remaining_ml: 50.0 },
        "Ready + valid Start → Infusing with remaining = VTBI"
    );
    for (rate, vtbi) in [(0.0, 50.0), (1500.0, 50.0), (f32::NAN, 50.0), (125.0, 0.0), (125.0, -1.0)] {
        assert_eq!(
            next(PumpState::Ready, Event::Start { rate_ml_h: rate, vtbi_ml: vtbi }),
            PumpState::Ready,
            "invalid program (rate {rate}, VTBI {vtbi}) must be rejected: stay Ready"
        );
    }
}

#[test]
fn infusion_counts_down_and_completes() {
    let mut s = infusing();
    assert_eq!(s, PumpState::Infusing { rate_ml_h: 1200.0, remaining_ml: 5.0 });
    for left in [4.0, 3.0, 2.0, 1.0] {
        s = next(s, TICK3);
        assert_eq!(s, PumpState::Infusing { rate_ml_h: 1200.0, remaining_ml: left }, "1200 ml/h for 3 s = 1 ml");
    }
    s = next(s, TICK3);
    assert_eq!(s, PumpState::Complete, "VTBI delivered → Complete");
    assert_eq!(next(s, TICK3), PumpState::Complete, "ticks in Complete change nothing");
}

#[test]
fn pause_and_resume_keep_the_program() {
    let s = run(infusing(), &[TICK3, Event::Pause]);
    assert_eq!(s, PumpState::Paused { rate_ml_h: 1200.0, remaining_ml: 4.0 });
    assert_eq!(run(s, &[TICK, TICK, TICK]), s, "a paused pump delivers nothing");
    assert_eq!(next(s, Event::Resume), PumpState::Infusing { rate_ml_h: 1200.0, remaining_ml: 4.0 });
    assert_eq!(next(PumpState::Idle, Event::Resume), PumpState::Idle, "Resume makes no sense in Idle: unchanged");
}

#[test]
fn occlusion_alarm_latches_until_acknowledged() {
    // 360 ml/h, pressure normal for 30 s, then the line kinks: +3 kPa per second
    let mut s = run(PumpState::Idle, &[Event::Prime, TICK, TICK, TICK, TICK, Event::Start { rate_ml_h: 360.0, vtbi_ml: 100.0 }]);
    let (mut pressure, mut code) = (Vec::new(), Vec::new());
    let mut alarm_at = None;
    for t in 0..80 {
        let kpa = if t < 30 { 20.0 } else if t < 62 { 20.0 + 3.0 * (t - 30) as f32 } else { 15.0 };
        s = next(s, Event::Pressure { kpa });
        s = next(s, TICK);
        if t == 65 {
            s = next(s, Event::Stop); // must NOT clear the alarm
            s = next(s, Event::Resume);
        }
        if t == 70 {
            s = next(s, Event::AlarmAck);
        }
        if alarm_at.is_none() && matches!(s, PumpState::Alarm(_)) {
            alarm_at = Some((t, s));
        }
        pressure.push(kpa);
        code.push(match s {
            PumpState::Idle => 0.0,
            PumpState::Priming { .. } => 10.0,
            PumpState::Ready => 20.0,
            PumpState::Infusing { .. } => 30.0,
            PumpState::Paused { .. } => 40.0,
            PumpState::Complete => 50.0,
            PumpState::Alarm(_) => 60.0,
        });
    }
    viz(
        "1_occlusion",
        format!(
            r#"{{"kind":"plot","title":"Occlusion scenario through your next()","xLabel":"time (s)","yLabel":"kPa  ·  state","series":[{{"name":"line pressure (kPa)","data":[{}]}},{{"name":"state: 0 Idle, 20 Ready, 30 Infusing, 60 Alarm","data":[{}],"step":true}}],"hlines":[{{"y":80,"label":"occlusion limit"}}]}}"#,
            join(&pressure),
            join(&code)
        ),
    );
    let (t, st) = alarm_at.expect("pressure rose to 110 kPa but no alarm was raised");
    assert_eq!(t, 51, "80 kPa (t = 50 s) is not *above* the limit; the alarm must fire at 83 kPa (t = 51 s), got t = {t}");
    assert_eq!(st, PumpState::Alarm(AlarmKind::Occlusion { kpa: 83.0 }), "the alarm stores the pressure that triggered it");
    assert_eq!(code[69], 60.0, "Stop, Resume, Ticks and normal pressure must not clear a latched alarm");
    assert_eq!(s, PumpState::Ready, "after AlarmAck an occlusion returns to Ready (the line is still primed)");
}

#[test]
fn air_in_line_forces_repriming() {
    assert_eq!(next(infusing(), Event::AirDetected), PumpState::Alarm(AlarmKind::AirInLine));
    let priming = PumpState::Priming { remaining_ml: 1.0 };
    let s = next(priming, Event::AirDetected);
    assert_eq!(s, PumpState::Alarm(AlarmKind::AirInLine), "air while priming is an alarm too");
    assert_eq!(next(s, Event::AlarmAck), PumpState::Idle, "after air in line the set must be re-primed: AlarmAck → Idle");
    assert_eq!(next(PumpState::Ready, Event::AirDetected), PumpState::Ready, "no fluid moving in Ready: ignore");
    let paused = PumpState::Paused { rate_ml_h: 50.0, remaining_ml: 10.0 };
    assert_eq!(next(paused, Event::Pressure { kpa: 150.0 }), paused, "occlusion is only checked while Infusing");
}

#[test]
fn stop_aborts_everything_except_an_alarm() {
    for s in [infusing(), PumpState::Ready, PumpState::Priming { remaining_ml: 1.0 }, PumpState::Complete, PumpState::Paused { rate_ml_h: 1.0, remaining_ml: 1.0 }] {
        assert_eq!(next(s, Event::Stop), PumpState::Idle, "Stop from {s:?} → Idle");
    }
    let alarm = PumpState::Alarm(AlarmKind::Occlusion { kpa: 90.0 });
    assert_eq!(next(alarm, Event::Stop), alarm, "an alarm must be acknowledged, Stop doesn't clear it");
    assert_eq!(next(alarm, Event::AirDetected), alarm, "the first alarm stays latched");
}

#[test]
fn helper_functions_read_the_state() {
    let inf = PumpState::Infusing { rate_ml_h: 100.0, remaining_ml: 7.5 };
    let paused = PumpState::Paused { rate_ml_h: 100.0, remaining_ml: 3.0 };
    assert!(motor_enabled(&inf) && motor_enabled(&PumpState::Priming { remaining_ml: 1.0 }), "motor runs while priming and infusing");
    for s in [PumpState::Idle, PumpState::Ready, paused, PumpState::Complete, PumpState::Alarm(AlarmKind::AirInLine)] {
        assert!(!motor_enabled(&s), "motor must be off in {s:?}");
    }
    assert_eq!(remaining_ml(&inf), Some(7.5));
    assert_eq!(remaining_ml(&paused), Some(3.0));
    assert_eq!(remaining_ml(&PumpState::Priming { remaining_ml: 1.0 }), None, "priming volume isn't the patient's VTBI");
    assert_eq!(alarm_message(&PumpState::Alarm(AlarmKind::Occlusion { kpa: 95.4 })), Some("OCCLUSION 95 kPa".to_string()));
    assert_eq!(alarm_message(&PumpState::Alarm(AlarmKind::AirInLine)), Some("AIR IN LINE".to_string()));
    assert_eq!(alarm_message(&inf), None);
}
