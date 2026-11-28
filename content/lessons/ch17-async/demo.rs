// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to change the blink timing and the cuff target: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let ok = |good: bool, expected: &str| if good { "✓".to_string() } else { format!("✗ expected {expected}") };
    let on_ms = boti::slider("LED on time (ms)", 200.0, 10.0, 500.0) as u64;
    let off_ms = boti::slider("LED off time (ms)", 300.0, 10.0, 500.0) as u64;
    let target = boti::slider("cuff target (mmHg)", 180.0, 50.0, 260.0) as f32;
    // the clock is virtual: sleeping 1000 ms takes no real time, so all of this runs instantly

    // 1 · blink 3 times, 200 ms on / 300 ms off
    let clock = Clock::new();
    let led = Led::new();
    block_on(&clock, blink(&led, &clock, 3, 200, 300));
    let edges = led.events();
    let want = vec![(0, true), (200, false), (500, true), (700, false), (1000, true), (1200, false)];
    println!("1. blink(3, 200, 300) → edges (ms, on) {edges:?}  {}", ok(edges == want, &format!("{want:?}")));
    println!("   finished at {} ms  {}", clock.now(), ok(clock.now() == 1500, "1500"));
    // the same with the sliders' timing, drawn as the LED's level over time
    let (clock, led) = (Clock::new(), Led::new());
    block_on(&clock, blink(&led, &clock, 4, on_ms, off_ms));
    let total = clock.now().max(1);
    let level: Vec<u8> = (0..=400).map(|i| {
        let t = total * i / 400;
        led.events().iter().filter(|(at, _)| *at <= t).last().map_or(0, |(_, on)| *on as u8)
    }).collect();
    boti::chart(&format!("blink(4, {on_ms}, {off_ms}): LED level")).x_label("virtual time (ms)").y_label("1 = on")
        .x_range(0.0, total as f64).steps("LED", &level).show();

    // 2 · average 4 readings of a slowly rising temperature (20 °C + 1 °C per 100 ms), 50 ms apart
    let clock = Clock::new();
    let thermo = Sensor::new(|t| 20.0 + t as f32 / 100.0);
    let avg = block_on(&clock, read_sensor_avg(&thermo, &clock, 4, 50));
    println!("2. read_sensor_avg(4 × 50 ms) → {avg:.3} °C  {}, {} reads, clock {} ms", ok((avg - 20.75).abs() < 1e-4, "20.750 (reads at 0, 50, 100, 150 ms)"), thermo.reads(), clock.now());
    let none = block_on(&clock, read_sensor_avg(&thermo, &clock, 0, 50));
    println!("   with n = 0 → {none}  {}", ok(none == 0.0 && clock.now() == 200, "0 and no waiting"));

    // 3 · blink and sample at the same time: join runs both, so it ends at 1000 ms, not 2000
    let (clock, led) = (Clock::new(), Led::new());
    let thermo = Sensor::new(|t| 20.0 + t as f32 / 100.0);
    let avg = block_on(&clock, blink_while_sampling(&led, &thermo, &clock));
    println!("3. blink_while_sampling → avg {avg:.2} °C  {}, {} LED edges, finished at {} ms  {}",
        ok((avg - 24.5).abs() < 1e-4, "24.50"), led.events().len(), clock.now(), ok(clock.now() == 1000, "1000 (concurrent!)"));

    // 4 · inflate a blood-pressure cuff (it levels off near 250 mmHg) until it reaches the target; poll every 100 ms
    let cuff_at = |t: u64| 250.0 * (1.0 - (-(t as f32) / 1500.0).exp());
    let cuff = Sensor::new(|t| 250.0 * (1.0 - (-(t as f32) / 1500.0).exp()));
    let clock = Clock::new();
    let fixed = block_on(&clock, wait_for_level(&cuff, &clock, 180.0, 100, 3000));
    println!("4. wait for 180 mmHg (timeout 3000 ms) → {fixed:?}  {}", ok(fixed == Some(2000), "Some(2000)"));
    let clock = Clock::new();
    let late = block_on(&clock, wait_for_level(&cuff, &clock, 180.0, 100, 1000));
    println!("   with a 1000 ms timeout → {late:?}  {}, gave up at {} ms  {}", ok(late.is_none(), "None"), clock.now(), ok(clock.now() == 1000, "1000"));
    let clock = Clock::new();
    let reached = block_on(&clock, wait_for_level(&cuff, &clock, target, 100, 3000));
    let stop = reached.unwrap_or(clock.now());
    println!("   slider: wait for {target:.0} mmHg → {reached:?} ({})", if reached.is_some() { "reached" } else { "timed out" });
    let pressure: Vec<f32> = (0..=300).map(|i| cuff_at(i * 10)).collect();
    let polled: Vec<f32> = (0..=300).map(|i| cuff_at((i * 10).min(stop) / 100 * 100)).collect(); // what each poll saw
    boti::chart("wait_for_level: cuff pressure").x_label("virtual time (ms)").y_label("mmHg").x_range(0.0, 3000.0)
        .line("cuff pressure", &pressure).steps("last poll", &polled).hline(target, "target").show();

    // 5 · a hand-written future: Pending 3 times (waking itself), then Ready — polled by hand here
    let mut countdown = Countdown::new(3);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    let mut pendings = 0;
    while std::pin::Pin::new(&mut countdown).poll(&mut cx).is_pending() && pendings < 10 {
        pendings += 1;
    }
    println!("5. Countdown::new(3) → Pending {pendings} times, then Ready  {}", ok(pendings == 3, "3"));
}
