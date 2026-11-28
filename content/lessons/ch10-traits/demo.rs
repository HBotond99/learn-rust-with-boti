// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to change the blink timing: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    use std::sync::atomic::{AtomicU32, Ordering};
    let on_ms = boti::slider("blink: on time (ms)", 100.0, 10.0, 150.0) as u32;
    let off_ms = boti::slider("blink: off time (ms)", 50.0, 10.0, 150.0) as u32;
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // A pretend clock: Delay adds to it instead of sleeping, and ScopePin writes down (time, level) like a logic analyzer.
    // Both are our own types: because they implement the traits, your generic code works with them unchanged.
    static NOW_MS: AtomicU32 = AtomicU32::new(0);
    struct Delay;
    impl DelayMs for Delay {
        fn delay_ms(&mut self, ms: u32) {
            NOW_MS.fetch_add(ms, Ordering::Relaxed);
        }
    }
    struct ScopePin {
        log: Vec<(u32, u8)>,
    }
    impl OutputPin for ScopePin {
        fn set_high(&mut self) {
            self.log.push((NOW_MS.load(Ordering::Relaxed), 1));
        }
        fn set_low(&mut self) {
            self.log.push((NOW_MS.load(Ordering::Relaxed), 0));
        }
    }
    // turn the log into one level per millisecond, for the chart
    let wave = |log: &[(u32, u8)], end_ms: u32| -> Vec<u8> {
        let mut level = 0;
        (0..end_ms).map(|t| { for &(_, l) in log.iter().filter(|e| e.0 == t) { level = l; } level }).collect()
    };

    // 1: the LED model counts rising edges
    let mut led = LedPin::new();
    led.set_high();
    led.set_high(); // already high: not a new edge
    led.set_low();
    println!("1. set_high, set_high, set_low → {led:?}  {}", mark(!led.is_high && led.rising_edges == 1, "is_high false, rising_edges 1"));

    // 2: the default method from the trait
    led.set_state(true);
    println!("2. set_state(true) → {led:?}  {}", mark(led.is_high && led.rising_edges == 2, "is_high true, rising_edges 2"));

    // 3: one pulse of 20 ms
    led.set_low();
    let start = NOW_MS.load(Ordering::Relaxed);
    pulse(&mut led, &mut Delay, 20);
    let waited = NOW_MS.load(Ordering::Relaxed) - start;
    println!("3. pulse(20 ms) → {led:?}, waited {waited} ms  {}", mark(!led.is_high && led.rising_edges == 3 && waited == 20, "ends low, rising_edges 3, waited 20 ms"));

    // 4: the same Blinker works with any pin: here our ScopePin, so we can draw the waveform
    NOW_MS.store(0, Ordering::Relaxed);
    let mut blinker = Blinker::new(ScopePin { log: Vec::new() }, Delay);
    blinker.blink(3, on_ms, off_ms);
    let (scope, _delay) = blinker.release();
    let took = NOW_MS.load(Ordering::Relaxed);
    let highs = scope.log.iter().filter(|e| e.1 == 1).count();
    println!("4. blink(3, {on_ms}, {off_ms}) then release() → {highs} times high, took {took} ms  {}", mark(highs == 3 && took == 3 * (on_ms + off_ms), &format!("3 times high, {} ms", 3 * (on_ms + off_ms))));
    boti::chart(&format!("Blinker::blink(3, {on_ms}, {off_ms}) on a recording pin"))
        .x_label("time (ms)")
        .y_label("pin level (1 = high)")
        .x_range(0.0, (took + 49) as f64)
        .steps("pin", &wave(&scope.log, took + 50))
        .show();

    // 5: a stepper: 4 steps forward, 2 back, then 0 (nothing). main is in the same module, so it may peek at private fields.
    NOW_MS.store(0, Ordering::Relaxed);
    let mut stepper = StepperDriver::new(ScopePin { log: Vec::new() }, ScopePin { log: Vec::new() }, Delay);
    let mut positions = Vec::new();
    for steps in [4, -2, 0] {
        stepper.move_steps(steps, 10);
        positions.push(stepper.position());
    }
    let pulses = stepper.step.log.iter().filter(|e| e.1 == 1).count();
    println!("5. move_steps(4), (-2), (0) → position() {positions:?}, {pulses} step pulses  {}", mark(positions == [4, 2, 2] && pulses == 6, "[4, 2, 2], 6 step pulses"));
    let end = NOW_MS.load(Ordering::Relaxed) + 10;
    let dir: Vec<u8> = wave(&stepper.dir.log, end).iter().map(|&l| l + 2).collect(); // lifted by 2 so the lines don't overlap
    boti::chart("StepperDriver: move_steps(4, 10 ms) then move_steps(-2, 10 ms)")
        .x_label("time (ms)")
        .x_range(0.0, (end - 1) as f64)
        .steps("dir pin (+2): high = forward", &dir)
        .steps("step pin: one pulse per step", &wave(&stepper.step.log, end))
        .show();

    // 6: the SuperMini's blue LED is active-low: "on" (set_high) must drive the real pin LOW
    let mut blue = ActiveLow { inner: LedPin::new() };
    blue.set_high();
    let lit_pin = blue.inner.is_high;
    blue.set_low();
    println!("6. ActiveLow: set_high → inner pin high = {lit_pin}, set_low → inner pin high = {}  {}", blue.inner.is_high, mark(!lit_pin && blue.inner.is_high, "false, then true"));
}
