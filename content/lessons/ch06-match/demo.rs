// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to change the infusion: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    use PumpState::*;
    let mark = |ok: bool, expected: String| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: single steps of your state machine: (state, event, the state the rules say comes next)
    let infusing = Infusing { rate_ml_h: 360.0, remaining_ml: 50.0 };
    let occluded = Alarm(AlarmKind::Occlusion { kpa: 95.0 });
    let cases = [
        (Idle, Event::Prime, Priming { remaining_ml: 2.0 }, "rule 7: start priming 2 ml"),
        (Priming { remaining_ml: 2.0 }, Event::Tick { dt_s: 4.0 }, Ready, "rule 8: 4 s × 0.5 ml/s primes it"),
        (Ready, Event::Start { rate_ml_h: 360.0, vtbi_ml: 50.0 }, infusing, "rule 9: valid rate"),
        (Ready, Event::Start { rate_ml_h: 5000.0, vtbi_ml: 50.0 }, Ready, "rule 9's guard: rate too high, ignored"),
        (infusing, Event::Tick { dt_s: 60.0 }, Infusing { rate_ml_h: 360.0, remaining_ml: 44.0 }, "rule 10: 6 ml in a minute"),
        (infusing, Event::Pressure { kpa: 95.0 }, occluded, "rule 6: 95 kPa > 80"),
        (occluded, Event::Stop, occluded, "rule 3: alarms latch, Stop is ignored"),
        (occluded, Event::AlarmAck, Ready, "rule 2: line still primed"),
        (infusing, Event::AirDetected, Alarm(AlarmKind::AirInLine), "rule 5"),
        (Alarm(AlarmKind::AirInLine), Event::AlarmAck, Idle, "rule 1: must re-prime"),
    ];
    for (state, event, want, why) in cases {
        let got = next(state, event);
        println!("1. {state:?} + {event:?} → {got:?}  ({why})  {}", mark(got == want, format!("{want:?}")));
    }

    // 2, 3 and 4: questions about a state
    let paused = Paused { rate_ml_h: 360.0, remaining_ml: 12.0 };
    println!("2. motor_enabled: Priming → {}, Paused → {}  {}", motor_enabled(&Priming { remaining_ml: 1.0 }), motor_enabled(&paused),
        mark(motor_enabled(&Priming { remaining_ml: 1.0 }) && !motor_enabled(&paused), "true, false".into()));
    println!("3. remaining_ml: Paused → {:?}, Ready → {:?}  {}", remaining_ml(&paused), remaining_ml(&Ready), mark(remaining_ml(&paused) == Some(12.0) && remaining_ml(&Ready).is_none(), "Some(12.0), None".into()));
    let (m1, m2, m3) = (alarm_message(&occluded), alarm_message(&Alarm(AlarmKind::AirInLine)), alarm_message(&Ready));
    println!("4. alarm_message → {m1:?}, {m2:?}, {m3:?}  {}", mark(m1.as_deref() == Some("OCCLUSION 95 kPa") && m2.as_deref() == Some("AIR IN LINE") && m3.is_none(), "Some(\"OCCLUSION 95 kPa\"), Some(\"AIR IN LINE\"), None".into()));

    // A whole infusion, one Tick per second: prime, start, a pressure spike, acknowledge, restart, pause, resume
    let rate = boti::slider("infusion rate (ml/h)", 150.0, 10.0, 600.0) as f32;
    let spike = boti::slider("pressure spike at 120 s (kPa)", 95.0, 0.0, 150.0) as f32;
    let mut state = Idle;
    let (mut level, mut motor, mut left) = (Vec::new(), Vec::new(), Vec::new());
    println!("   timeline at {rate:.0} ml/h, 10 ml to infuse:");
    for t in 0..480 {
        let mut events = match t {
            0 => vec![Event::Prime],
            10 | 160 => vec![Event::Start { rate_ml_h: rate, vtbi_ml: 10.0 }],
            120 => vec![Event::Pressure { kpa: spike }],
            150 => vec![Event::AlarmAck],
            240 => vec![Event::Pause],
            270 => vec![Event::Resume],
            _ => vec![],
        };
        events.push(Event::Tick { dt_s: 1.0 });
        for e in events {
            let new = next(state, e);
            if std::mem::discriminant(&new) != std::mem::discriminant(&state) {
                println!("     t = {t:>3} s: {e:?} → {new:?}{}", alarm_message(&new).map(|m| format!("  ALARM: {m}")).unwrap_or_default());
            }
            state = new;
        }
        // a number per state for the chart: 0 Idle, 1 Priming, 2 Ready, 3 Infusing, 4 Paused, 5 Complete, 6 Alarm
        level.push(match state { Idle => 0u8, Priming { .. } => 1, Ready => 2, Infusing { .. } => 3, Paused { .. } => 4, Complete => 5, Alarm(_) => 6 });
        motor.push(if motor_enabled(&state) { 1u8 } else { 0 });
        left.push(remaining_ml(&state).unwrap_or(f32::NAN));
    }
    boti::chart("Pump state (0 Idle, 1 Priming, 2 Ready, 3 Infusing, 4 Paused, 5 Complete, 6 Alarm)").x_label("time (s)").y_label("state")
        .x_range(0.0, 479.0).steps("state", &level).steps("motor_enabled", &motor).show();
    boti::chart("remaining_ml (gap = None)").x_label("time (s)").y_label("ml").x_range(0.0, 479.0).line("remaining", &left).show();
}
