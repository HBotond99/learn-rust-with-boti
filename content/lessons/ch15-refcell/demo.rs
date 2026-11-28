// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to make the main loop slower or busier: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    let ok = |good: bool, expected: &str| if good { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1 · a pulse oximeter raising alarms into a mock (raise takes &self, the RefCell lets it record anyway)
    let alarm = MockAlarm::new();
    for spo2 in [97, 88, 82] {
        check_spo2(spo2, &alarm);
    }
    let raised = alarm.raised.borrow().clone();
    println!("1. check_spo2 for 97 %, 88 %, 82 % → {raised:?}  {}", ok(raised == ["SpO2 low: 88%", "SpO2 critical: 82%"], "[\"SpO2 low: 88%\", \"SpO2 critical: 82%\"]"));

    // 2 · the ADC "interrupt handler" fills a shared state; two samples before anyone collects → one overrun
    let state: Shared<AdcState> = Rc::new(RefCell::new(AdcState::default()));
    let missed = Rc::new(Cell::new(0));
    let mut isr = make_isr(&state, &missed);
    isr(1023);
    isr(1030);
    let (conv, over) = (state.borrow().conversions, state.borrow().overruns);
    println!("2. isr(1023), isr(1030) → conversions {conv}, overruns {over}  {}", ok((conv, over) == (2, 1), "2 and 1"));
    {
        let _busy = state.borrow(); // the main loop is reading the state right now…
        isr(999); // …so the ISR must not panic, it counts a miss instead
    }
    println!("   isr(999) while the state is borrowed → missed {}  {}", missed.get(), ok(missed.get() == 1 && state.borrow().conversions == 2, "missed 1, nothing else changed"));

    // 3 · the main loop collects the latest sample, leaving None behind
    let (first, second) = (take_sample(&state), take_sample(&state));
    println!("3. take_sample → {first:?}  {}, again → {second:?}  {}", ok(first == Some(1030), "Some(1030)"), ok(second.is_none(), "None"));

    // simulation: the ADC interrupt fires every 1 ms; the main loop collects every `period` ms
    // and is busy (holding a borrow) for `busy` ms right after collecting
    let period = boti::slider("main loop period (ms)", 3.0, 1.0, 20.0) as u32;
    let busy = (boti::slider("main loop busy time (ms)", 1.0, 0.0, 20.0) as u32).min(period);
    let sim = Rc::new(RefCell::new(AdcState::default()));
    let sim_missed = Rc::new(Cell::new(0));
    let mut sim_isr = make_isr(&sim, &sim_missed);
    let (mut raw_line, mut seen_line, mut last) = (Vec::new(), Vec::new(), 2048u16);
    for t in 0..300u32 {
        let raw = (2048.0 + 1500.0 * (t as f32 * std::f32::consts::TAU / 150.0).sin()) as u16;
        if t % period < busy {
            let _working = sim.borrow(); // main loop busy with the state
            sim_isr(raw);
        } else {
            sim_isr(raw);
        }
        if t % period == period - 1 {
            last = take_sample(&sim).unwrap_or(last); // nothing new → keep the old value
        }
        raw_line.push(raw);
        seen_line.push(last);
    }
    let s = sim.borrow();
    println!("   simulation, 300 ms: ISR handled {} samples ({} overwritten before the main loop took them = overruns), {} missed while the state was busy",
        s.conversions, s.overruns, sim_missed.get());
    boti::chart(&format!("What the main loop sees (collect every {period} ms, busy {busy} ms)"))
        .x_label("time (ms)").y_label("ADC counts").x_range(0.0, 299.0)
        .line("ADC input", &raw_line).steps("take_sample result", &seen_line).show();

    // 4 · a sensor tree: children own their nodes (Rc), parents are only known by a Weak link
    let bus = Node::new("i2c0");
    let (imu, accel, gyro) = (Node::new("imu"), Node::new("accel"), Node::new("gyro"));
    Node::attach(&bus, &imu);
    Node::attach(&imu, &accel);
    Node::attach(&imu, &gyro);
    let parent = accel.parent().map(|p| p.name.clone());
    println!("4. accel.parent() → {parent:?}  {}", ok(parent.as_deref() == Some("imu"), "Some(\"imu\")"));
    println!("   accel.path() → {:?}  {}", accel.path(), ok(accel.path() == "i2c0/imu/accel", "\"i2c0/imu/accel\""));
    println!("   imu.child_names() → {:?}  {}", imu.child_names(), ok(imu.child_names() == ["accel", "gyro"], "[\"accel\", \"gyro\"]"));
    drop(bus); // only a Weak pointed at the bus, so it is really gone now
    println!("   after drop(bus): imu.path() → {:?}  {}", imu.path(), ok(imu.path() == "imu", "\"imu\" (its own root)"));
}
