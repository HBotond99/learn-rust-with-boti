// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: alarm bytes from the safety microcontroller; unknown codes give None
    for (code, want) in [(1, Some(AlarmKind::Occlusion)), (2, Some(AlarmKind::AirInLine)), (3, Some(AlarmKind::DoorOpen)), (4, Some(AlarmKind::LowBattery)), (9, None)] {
        let a = alarm_from_code(code);
        println!("1. alarm_from_code({code}) → {a:?}  {}", mark(a == want, &format!("{want:?}")));
    }

    // 2: only rates from 0.1 to 1200 ml/h may start an infusion
    for (rate, ok) in [(25.0, true), (0.1, true), (5000.0, false), (f32::NAN, false)] {
        let s = start_infusion(rate);
        let want = if ok { Some(PumpState::Infusing { rate_ml_h: rate }) } else { None };
        println!("2. start_infusion({rate} ml/h) → {s:?}  {}", mark(s == want, &format!("{want:?}")));
    }

    // 3 and 4: ask a state whether it is an alarm, and how much reaches the patient in one minute
    let infusing = PumpState::Infusing { rate_ml_h: 360.0 };
    let priming = PumpState::Priming { remaining_ml: 2.0 };
    let air = PumpState::Alarm(AlarmKind::AirInLine);
    println!("3. {air:?}.alarm() → {:?}  {}", air.alarm(), mark(air.alarm() == Some(AlarmKind::AirInLine), "Some(AirInLine)"));
    println!("   {infusing:?}.alarm() → {:?}  {}", infusing.alarm(), mark(infusing.alarm().is_none(), "None"));
    let ml = infusing.delivered_ml(60.0);
    println!("4. 360 ml/h for 60 s → delivered_ml = {ml:.2} ml  (360 × 60 ÷ 3600)  {}", mark((ml - 6.0).abs() < 1e-4, "6.00 ml"));
    println!("   priming for 60 s → delivered_ml = {:.2} ml  (goes to waste)  {}", priming.delivered_ml(60.0), mark(priming.delivered_ml(60.0) == 0.0, "0.00 ml"));

    // 5 and 6: hold-last-valid filter, and what the display shows
    let held = accept_reading(Some(42.5), 250.0);
    println!("5. accept_reading(last 42.5, raw 250 kPa = out of range) → {held:?}  {}", mark(held == Some(42.5), "Some(42.5)"));
    let first = accept_reading(None, f32::NAN);
    println!("   accept_reading(nothing yet, raw NaN) → {first:?}  {}", mark(first.is_none(), "None"));
    let (t1, t2) = (pressure_text(Some(42.46)), pressure_text(None));
    println!("6. pressure_text(Some(42.46)) → \"{t1}\"  {}", mark(t1 == "42.5 kPa", "\"42.5 kPa\""));
    println!("   pressure_text(None) → \"{t2}\"  {}", mark(t2 == "--- kPa", "\"--- kPa\""));

    // A glitchy 20 s line-pressure trace: warm-up NaNs, a saturated ADC (250), a dropout (−20), a stray NaN
    let mut last: Option<f32> = None;
    let (mut raw, mut shown) = (Vec::new(), Vec::new());
    for i in 0..200 {
        let p = match i {
            0..10 => f32::NAN,
            80..95 => 250.0,
            140..150 => -20.0,
            120 => f32::NAN,
            _ => 40.0 + 5.0 * (i as f32 / 15.0).sin(),
        };
        last = accept_reading(last, p);
        if i % 50 == 0 || i == 85 || i == 145 { println!("   t = {:>4.1} s: raw {p:>6.1} → display \"{}\"", i as f32 / 10.0, pressure_text(last)); }
        raw.push(p); // NaN leaves a gap in the chart
        shown.push(last.unwrap_or(f32::NAN)); // None (nothing valid yet) is a gap too
    }
    boti::chart("Line pressure: raw sensor vs your hold-last-valid filter").x_label("time (s)").y_label("kPa").x_range(0.0, 20.0)
        .line("raw", &raw).line("accept_reading", &shown)
        .hline(PRESSURE_MAX_KPA, "valid max").hline(PRESSURE_MIN_KPA, "valid min").show();
}
