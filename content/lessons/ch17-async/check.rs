use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use task::*;

fn viz(name: &str, json: String) {
    if let Ok(dir) = std::env::var("VIZ_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")), json);
    }
}

fn join_f(v: &[f32]) -> String {
    v.iter()
        .map(|x| if x.is_finite() { format!("{x:.3}") } else { "null".into() })
        .collect::<Vec<_>>()
        .join(",")
}

/// A waker that counts how often it was woken.
struct CountingWaker(AtomicUsize);
impl Wake for CountingWaker {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn blink_logs_edges_at_the_right_times() {
    let clock = Clock::new();
    let led = Led::new();
    block_on(&clock, blink(&led, &clock, 3, 100, 400));
    assert_eq!(
        led.events(),
        vec![(0, true), (100, false), (500, true), (600, false), (1000, true), (1100, false)],
        "on at 0, off after on_ms, on again after off_ms, …"
    );
    assert_eq!(clock.now(), 1500, "3 × (100 + 400) ms must have elapsed: did you .await the sleeps?");

    let quiet = Led::new();
    let c2 = Clock::new();
    block_on(&c2, blink(&quiet, &c2, 0, 100, 100));
    assert!(quiet.events().is_empty(), "blinking 0 times must not touch the LED");
    assert_eq!(c2.now(), 0);
}

#[test]
fn sensor_average_samples_on_a_fixed_period() {
    let clock = Clock::new();
    let sensor = Sensor::new(|t| t as f32 / 10.0);
    let avg = block_on(&clock, read_sensor_avg(&sensor, &clock, 4, 250));
    assert_eq!(sensor.reads(), 4, "exactly n reads");
    assert!((avg - 37.5).abs() < 1e-4, "reads at t = 0, 250, 500, 750 ms → 0, 25, 50, 75 → avg 37.5, got {avg}");
    assert_eq!(clock.now(), 1000, "read, then wait one period, n times → 4 × 250 ms");
}

#[test]
fn sensor_average_of_zero_samples_returns_immediately() {
    let clock = Clock::new();
    let sensor = Sensor::new(|_| 1.0);
    let avg = block_on(&clock, read_sensor_avg(&sensor, &clock, 0, 100));
    assert_eq!(avg, 0.0, "n = 0 → 0.0 (no division by zero)");
    assert_eq!(sensor.reads(), 0, "n = 0 → no reads");
    assert_eq!(clock.now(), 0, "n = 0 → no waiting");
}

#[test]
fn blinking_and_sampling_run_concurrently() {
    let clock = Clock::new();
    let led = Led::new();
    let sensor = Sensor::new(|t| 20.0 + t as f32 / 100.0);
    let avg = block_on(&clock, blink_while_sampling(&led, &sensor, &clock));

    // timeline for the plot, 10 ms resolution
    let events = led.events();
    let mut led_line = Vec::new();
    let mut temp_line = Vec::new();
    let mut on = false;
    for t in (0..1000u64).step_by(10) {
        for &(at, s) in &events {
            if at == t {
                on = s;
            }
        }
        led_line.push(if on { 1.0 } else { 0.0 });
        temp_line.push(if t % 100 == 0 { (20.0 + t as f32 / 100.0) / 10.0 - 1.5 } else { f32::NAN });
    }
    viz(
        "1_tasks",
        format!(
            r#"{{"kind":"plot","title":"Two async tasks on one executor — finished at t = {} ms","xLabel":"virtual time (10 ms)","series":[{{"name":"LED (blink task)","data":[{}],"step":true}},{{"name":"sensor reads (scaled)","data":[{}]}}]}}"#,
            clock.now(),
            join_f(&led_line),
            join_f(&temp_line)
        ),
    );

    assert_eq!(
        clock.now(),
        1000,
        "both jobs take 1000 ms; run concurrently they finish at 1000 ms, not 2000 (use join, don't await one after the other)"
    );
    assert_eq!(led.events().len(), 10, "5 blinks = 10 LED edges");
    assert_eq!(sensor.reads(), 10, "10 sensor reads");
    assert!((avg - 24.5).abs() < 1e-4, "reads at 0..900 ms of 20 + t/100 → avg 24.5, got {avg}");
    assert_eq!(&events[..3], &[(0, true), (100, false), (200, true)], "the LED must blink while sampling, from t = 0");
}

#[test]
fn wait_for_level_returns_the_time_of_the_first_hit() {
    let clock = Clock::new();
    let sensor = Sensor::new(|t| t as f32 * 0.01);
    let hit = block_on(&clock, wait_for_level(&sensor, &clock, 3.0, 40, 1000));
    assert_eq!(hit, Some(320), "reads at 0, 40, …; the first ≥ 3.0 is at 320 ms (3.2)");
    assert_eq!(sensor.reads(), 9, "reads at 0, 40, …, 320 → 9 reads");
}

#[test]
fn wait_for_level_gives_up_at_the_timeout() {
    let clock = Clock::new();
    let sensor = Sensor::new(|_| 0.0);
    let hit = block_on(&clock, wait_for_level(&sensor, &clock, 100.0, 40, 200));
    assert_eq!(hit, None, "the level is never reached → None");
    assert_eq!(clock.now(), 200, "reads at 0, 40, …, 200, then give up without sleeping past 200 ms");
    assert_eq!(sensor.reads(), 6, "6 reads within the 200 ms window");
}

#[test]
fn wait_for_level_timeout_is_relative_to_the_start() {
    let clock = Clock::new();
    let sensor = Sensor::new(|t| if t >= 1100 { 5.0 } else { 0.0 });
    let hit = block_on(&clock, async {
        clock.sleep(1000).await; // the device booted 1 s ago
        wait_for_level(&sensor, &clock, 1.0, 30, 500).await
    });
    assert_eq!(hit, Some(1120), "started at 1000 ms; reads at 1000, 1030, 1060, 1090, 1120 → first hit at 1120");
}

#[test]
fn countdown_is_pending_n_times_and_wakes_itself() {
    let counter = Arc::new(CountingWaker(AtomicUsize::new(0)));
    let waker = Waker::from(Arc::clone(&counter));
    let mut cx = Context::from_waker(&waker);
    let mut fut = pin!(Countdown::new(3));

    for i in 1..=3 {
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Pending, "poll #{i} of Countdown::new(3) must be Pending");
    }
    assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(()), "poll #4 must be Ready");
    assert_eq!(
        counter.0.load(Ordering::SeqCst),
        3,
        "every Pending must call cx.waker().wake_by_ref(), or a real executor would never poll again"
    );

    let mut done = pin!(Countdown::new(0));
    assert_eq!(done.as_mut().poll(&mut cx), Poll::Ready(()), "Countdown::new(0) is ready at once");
}

#[test]
fn countdown_works_inside_async_code() {
    let clock = Clock::new();
    let t = block_on(&clock, async {
        Countdown::new(10).await;
        clock.now()
    });
    assert_eq!(t, 0, "yielding does not advance virtual time");
    let ((), ()) = block_on(&clock, join(Countdown::new(5), clock.sleep(50)));
    assert_eq!(clock.now(), 50, "a Countdown and a timer joined: done when the timer fires");
}
