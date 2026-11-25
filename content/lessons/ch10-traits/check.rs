use std::cell::RefCell;
use std::rc::Rc;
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

// ---- mock hardware: pins and a delay sharing one timeline ----

#[derive(Default)]
struct Timeline {
    now_ms: u32,
    events: Vec<(u32, &'static str, bool)>,
}
type Shared = Rc<RefCell<Timeline>>;

struct MockPin {
    name: &'static str,
    tl: Shared,
}
impl OutputPin for MockPin {
    fn set_high(&mut self) {
        let mut tl = self.tl.borrow_mut();
        let t = tl.now_ms;
        tl.events.push((t, self.name, true));
    }
    fn set_low(&mut self) {
        let mut tl = self.tl.borrow_mut();
        let t = tl.now_ms;
        tl.events.push((t, self.name, false));
    }
    // note: set_state is NOT overridden: your default method is used
}

struct MockDelay {
    tl: Shared,
}
impl DelayMs for MockDelay {
    fn delay_ms(&mut self, ms: u32) {
        self.tl.borrow_mut().now_ms += ms;
    }
}

/// Counts total delay, records nothing else
struct CountingDelay {
    total_ms: u32,
}
impl DelayMs for CountingDelay {
    fn delay_ms(&mut self, ms: u32) {
        self.total_ms += ms;
    }
}

fn rig() -> Shared {
    Rc::new(RefCell::new(Timeline::default()))
}
fn pin(name: &'static str, tl: &Shared) -> MockPin {
    MockPin { name, tl: tl.clone() }
}
fn events_of(tl: &Shared, name: &str) -> Vec<(u32, bool)> {
    tl.borrow().events.iter().filter(|e| e.1 == name).map(|e| (e.0, e.2)).collect()
}
/// Pin level sampled every `step` ms (starting low), as plot data
fn levels(ev: &[(u32, bool)], end: u32, step: u32, offset: f32) -> Vec<f32> {
    let mut out = Vec::new();
    let mut t = 0;
    while t < end {
        let lvl = ev.iter().filter(|e| e.0 <= t).last().map(|e| e.1).unwrap_or(false);
        out.push(offset + if lvl { 1.0 } else { 0.0 });
        t += step;
    }
    out
}

#[test]
fn led_pin_counts_only_rising_edges() {
    let mut led = LedPin::new();
    assert!(!led.is_high && led.rising_edges == 0, "a new LedPin starts low with 0 edges");
    led.set_high();
    assert!(led.is_high, "set_high must make the pin high");
    assert_eq!(led.rising_edges, 1);
    led.set_high();
    assert_eq!(led.rising_edges, 1, "high → high is not a rising edge");
    led.set_low();
    assert!(!led.is_high, "set_low must make the pin low");
    led.set_low();
    led.set_high();
    assert_eq!(led.rising_edges, 2, "low → high again: second edge");
}

#[test]
fn default_set_state_calls_the_required_methods() {
    let tl = rig();
    let mut p = pin("p", &tl);
    p.set_state(true);
    p.set_state(false);
    p.set_state(false);
    assert_eq!(
        events_of(&tl, "p"),
        vec![(0, true), (0, false), (0, false)],
        "set_state(true) must call set_high(), set_state(false) must call set_low()"
    );
    let mut led = LedPin::new();
    led.set_state(true);
    assert!(led.is_high && led.rising_edges == 1, "the default method works for LedPin too");
}

#[test]
fn pulse_is_high_for_exactly_width_ms() {
    let tl = rig();
    let mut p = pin("trigger", &tl);
    let mut d = MockDelay { tl: tl.clone() };
    pulse(&mut p, &mut d, 10);
    assert_eq!(events_of(&tl, "trigger"), vec![(0, true), (10, false)], "high at 0 ms, low at 10 ms");
    assert_eq!(tl.borrow().now_ms, 10, "no extra delay after the falling edge");
}

#[test]
fn blinker_drives_a_mock_pin_with_the_right_waveform() {
    let tl = rig();
    let mut b = Blinker::new(pin("led", &tl), MockDelay { tl: tl.clone() });
    b.blink(3, 100, 50);
    let ev = events_of(&tl, "led");
    let end = tl.borrow().now_ms;
    viz(
        "1_blink",
        format!(
            r#"{{"kind":"plot","title":"Blinker::blink(3, 100, 50) recorded by a mock pin","xLabel":"time (ms)","yLabel":"level","series":[{{"name":"led","data":[{}],"step":true}}]}}"#,
            join(&levels(&ev, end, 1, 0.0))
        ),
    );
    assert_eq!(
        ev,
        vec![(0, true), (100, false), (150, true), (250, false), (300, true), (400, false)],
        "expected 3 × (high 100 ms, low 50 ms) as (time, level) edges"
    );
    assert_eq!(end, 450, "3 × (100 + 50) ms in total");
}

#[test]
fn blinker_works_with_led_pin_and_releases_it() {
    let mut b = Blinker::new(LedPin::new(), CountingDelay { total_ms: 0 });
    b.blink(5, 20, 30);
    b.blink(0, 1000, 1000);
    let (led, delay) = b.release();
    assert_eq!(led.rising_edges, 5, "5 blinks = 5 rising edges");
    assert!(!led.is_high, "the LED must end low");
    assert_eq!(delay.total_ms, 250, "5 × (20 + 30) ms; blink(0, …) must not wait at all");
}

#[test]
fn active_low_adapter_inverts_the_pin() {
    let tl = rig();
    let mut led = active_low(pin("led_n", &tl));
    led.set_high();
    led.set_low();
    assert_eq!(events_of(&tl, "led_n"), vec![(0, false), (0, true)], "set_high → physical low, set_low → physical high");

    let tl2 = rig();
    let mut b = Blinker::new(active_low(pin("gpio8", &tl2)), MockDelay { tl: tl2.clone() });
    b.blink(1, 20, 10);
    assert_eq!(
        events_of(&tl2, "gpio8"),
        vec![(0, false), (20, true)],
        "a Blinker on an active-low LED pulls the pin low for the on-time"
    );
}

#[test]
fn stepper_generates_direction_and_step_pulses() {
    let tl = rig();
    let mut m = StepperDriver::new(pin("step", &tl), pin("dir", &tl), MockDelay { tl: tl.clone() });
    m.move_steps(3, 2);
    m.move_steps(-2, 3);
    let end = tl.borrow().now_ms;
    let step = events_of(&tl, "step");
    let dir = events_of(&tl, "dir");
    viz(
        "2_stepper",
        format!(
            r#"{{"kind":"plot","title":"StepperDriver: move_steps(3, 2) then move_steps(-2, 3)","xLabel":"time (ms)","yLabel":"level","series":[{{"name":"STEP","data":[{}],"step":true}},{{"name":"DIR (+1.5)","data":[{}],"step":true}}]}}"#,
            join(&levels(&step, end + 2, 1, 0.0)),
            join(&levels(&dir, end + 2, 1, 1.5))
        ),
    );
    assert_eq!(dir, vec![(0, true), (12, false)], "DIR high before the forward move, low before the reverse move");
    assert_eq!(
        step,
        vec![(0, true), (2, false), (4, true), (6, false), (8, true), (10, false), (12, true), (15, false), (18, true), (21, false)],
        "each step = high for half_period, then low for half_period"
    );
    assert_eq!(end, 24, "3 × 4 ms + 2 × 6 ms");
}

#[test]
fn stepper_tracks_position_and_ignores_zero() {
    let tl = rig();
    let mut m = StepperDriver::new(pin("step", &tl), pin("dir", &tl), MockDelay { tl: tl.clone() });
    assert_eq!(m.position(), 0, "starts at 0");
    m.move_steps(200, 1);
    m.move_steps(-50, 1);
    assert_eq!(m.position(), 150, "200 forward, 50 back");
    let n = tl.borrow().events.len();
    let t = tl.borrow().now_ms;
    m.move_steps(0, 100);
    assert_eq!(tl.borrow().events.len(), n, "move_steps(0, …) must not touch any pin");
    assert_eq!(tl.borrow().now_ms, t, "move_steps(0, …) must not wait");
    assert_eq!(m.position(), 150);
    let rising = events_of(&tl, "step").iter().filter(|e| e.1).count();
    assert_eq!(rising, 250, "250 step pulses in total");
}
