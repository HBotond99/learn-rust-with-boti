// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to change the blinker's on/off times: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: the mock pin remembers every write (true = high), even a repeated one
    let mut pin = MockPin::new();
    pin.set_high();
    pin.set_low();
    pin.set_low();
    println!("1. high, low, low → high? {}, log {:?}  {}", pin.is_set_high(), pin.log,
        mark(!pin.is_set_high() && pin.log == [true, false, false], "false, [true, false, false]"));

    // 2: an LED wired from 3V3 into the pin lights up when the pin is LOW
    let mut led = ActiveLow::new(MockPin::new());
    led.set_high();
    let on = led.is_set_high();
    led.set_low();
    let off = led.is_set_high();
    let physical = led.into_inner().log;
    println!("2. LED on → logical {on}, then off → logical {off}; physical writes {physical:?}  {}",
        mark(on && !off && physical == [false, true], "true, false; physical [false, true] (inverted)"));

    // 3: the heartbeat: on 0–100 ms and 200–300 ms of every second
    let checks = [(0, true), (99, true), (100, false), (250, true), (300, false), (1050, true)];
    let ok = checks.iter().all(|&(t, want)| heartbeat_pattern(t) == want);
    let picture: String = (0..1000).step_by(50).map(|t| if heartbeat_pattern(t) { '#' } else { '.' }).collect();
    println!("3. heartbeat, one char per 50 ms: {picture}  {}", mark(ok, "##..##.............. (on at 0, 99, 250, 1050 ms; off at 100, 300 ms)"));

    // 4: the non-blocking blinker from the task's example: 250 ms on / 750 ms off, then one big tick(2500)
    let mut blinker = Blinker::new(MockPin::new(), 250, 750);
    let started_on = blinker.is_on() && blinker.pin().is_set_high();
    blinker.tick(2500);
    let toggles = blinker.pin().log.len() - 1; // the first write is the switch-on in new()
    println!("4. new(250, 750) starts on? {started_on}; after tick(2500): on? {}, toggles {toggles}  {}", blinker.is_on(),
        mark(started_on && !blinker.is_on() && toggles == 5, "starts on; then off with 5 toggles"));

    // Now with the sliders: 3 s of 10 ms ticks, like a main loop that also does other work
    let on_ms = boti::slider("on time (ms)", 250.0, 10.0, 1000.0) as u32;
    let off_ms = boti::slider("off time (ms)", 750.0, 10.0, 2000.0) as u32;
    let mut blinker = Blinker::new(MockPin::new(), on_ms, off_ms);
    let (mut led_trace, mut heart_trace) = (Vec::new(), Vec::new());
    for t in (0..3000).step_by(10) {
        led_trace.push(blinker.is_on() as u8);
        heart_trace.push(heartbeat_pattern(t) as u8);
        blinker.tick(10);
    }
    // count the phase boundaries in 3000 ms by hand, to compare with your blinker's pin log
    let (mut t, mut phase_on, mut expected) = (0, true, 0);
    loop {
        t += if phase_on { on_ms } else { off_ms };
        if t > 3000 { break; }
        expected += 1;
        phase_on = !phase_on;
    }
    let toggles = blinker.pin().log.len() - 1;
    println!("   {on_ms} ms on / {off_ms} ms off for 3 s → {toggles} toggles  {}", mark(toggles == expected, &expected.to_string()));
    boti::chart("Your Blinker (1 = LED on)").x_label("time (ms)").x_range(0.0, 2990.0).steps("blinker", &led_trace).show();
    boti::chart("heartbeat_pattern (1 = LED on)").x_label("time (ms)").x_range(0.0, 2990.0).steps("heartbeat", &heart_trace).show();
}
