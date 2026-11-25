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

fn drain<T>(ch: &Channel<T>) -> Vec<T> {
    let mut v = Vec::new();
    while let Some(x) = ch.try_receive() {
        v.push(x);
    }
    v
}

/// A bouncy button (pull-up: high = released). Real presses at 100 ms and 700 ms;
/// release bounce at 300 ms; a 5 ms glitch at 500 ms.
fn bouncy_button() -> ButtonPin {
    ButtonPin::new(
        true,
        &[
            (100, false), (102, true), (103, false), (105, true), (106, false), // press + bounce
            (300, true), (301, false), (303, true),                             // release + bounce
            (500, false), (505, true),                                          // EMI glitch
            (700, false), (900, true),                                          // clean press
        ],
    )
}

#[test]
fn ticker_fires_on_an_exact_grid() {
    let mut ex = Executor::new();
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    ex.spawn(async move {
        let mut ticker = Ticker::every_ms(10);
        for _ in 0..5 {
            ticker.next().await;
            l.borrow_mut().push(now_ms());
        }
    });
    ex.run_until(1_000);
    assert_eq!(*log.borrow(), vec![10, 20, 30, 40, 50], "a 10 ms ticker ticks at 10, 20, 30 … ms");
}

#[test]
fn ticker_does_not_drift_when_work_takes_time() {
    let mut ex = Executor::new();
    let ticker_log = Rc::new(RefCell::new(Vec::new()));
    let l = ticker_log.clone();
    ex.spawn(async move {
        let mut ticker = Ticker::every_ms(10);
        for _ in 0..20 {
            ticker.next().await;
            l.borrow_mut().push(now_ms());
            simulate_cpu_work(3); // the control law takes 3 ms
        }
    });
    ex.run_until(1_000);

    // the naive loop for comparison: sleep 10 ms *after* the work
    let mut ex = Executor::new();
    let naive_log = Rc::new(RefCell::new(Vec::new()));
    let l = naive_log.clone();
    ex.spawn(async move {
        for _ in 0..20 {
            Timer::after_ms(10).await;
            l.borrow_mut().push(now_ms());
            simulate_cpu_work(3);
        }
    });
    ex.run_until(1_000);

    let ticker_err: Vec<f32> =
        ticker_log.borrow().iter().enumerate().map(|(i, &t)| t as f32 - 10.0 * (i + 1) as f32).collect();
    let naive_err: Vec<f32> =
        naive_log.borrow().iter().enumerate().map(|(i, &t)| t as f32 - 10.0 * (i + 1) as f32).collect();
    viz(
        "1_drift",
        format!(
            r#"{{"kind":"plot","title":"100 Hz loop with 3 ms of work per cycle: timing error vs. the ideal grid","xLabel":"tick #","yLabel":"lateness (ms)","series":[{{"name":"your Ticker","data":[{}]}},{{"name":"Timer::after(10 ms) in a loop","data":[{}]}}]}}"#,
            join(&ticker_err),
            join(&naive_err)
        ),
    );
    let expected: Vec<u64> = (1..=20).map(|i| i * 10).collect();
    assert_eq!(
        *ticker_log.borrow(),
        expected,
        "work inside the loop must not shift the ticks: schedule from the previous deadline, not from now"
    );
}

#[test]
fn late_ticker_keeps_its_original_grid() {
    let mut ex = Executor::new();
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    ex.spawn(async move {
        let mut ticker = Ticker::every_ms(10);
        ticker.next().await;
        l.borrow_mut().push(now_ms()); // 10
        simulate_cpu_work(15); // overrun: now 25, the 20 ms tick is missed
        ticker.next().await;
        l.borrow_mut().push(now_ms()); // the 20 ms tick is already due → right away
        ticker.next().await;
        l.borrow_mut().push(now_ms()); // back on the grid
        ticker.next().await;
        l.borrow_mut().push(now_ms());
    });
    ex.run_until(1_000);
    assert_eq!(
        *log.borrow(),
        vec![10, 25, 30, 40],
        "a late tick returns immediately, and the following ticks stay on the 10 ms grid"
    );
}

#[test]
fn sampler_sends_timestamped_samples() {
    let mut ex = Executor::new();
    let ch = Channel::new(16);
    let mut n = 0u16;
    let read = move || {
        n += 100;
        simulate_cpu_work(2); // a slow blocking ADC driver
        n
    };
    ex.spawn(sample_task(20, 5, read, ch.clone()));
    ex.run_until(1_000);
    let got = drain(&ch);
    let want: Vec<Sample> =
        (1..=5).map(|i| Sample { t_ms: 20 * i as u64, value: 100 * i as u16 }).collect();
    assert_eq!(
        got, want,
        "5 samples at 20, 40 … 100 ms, timestamped before the (slow) read, values in read order"
    );
}

#[test]
fn sampler_and_averager_talk_through_a_small_channel() {
    let mut ex = Executor::new();
    let ch = Channel::new(2); // tiny buffer: the sampler must wait when it's full
    let out = Rc::new(RefCell::new(Vec::new()));
    let mut v = 0u16;
    ex.spawn(sample_task(10, 8, move || { v += 10; v }, ch.clone()));
    ex.spawn(averager_task(ch.clone(), 4, 8, out.clone()));
    ex.run_until(1_000);
    let got = out.borrow().clone();
    let want = vec![
        (10, 10.0),
        (20, 15.0),
        (30, 20.0),
        (40, 25.0),
        (50, 35.0),
        (60, 45.0),
        (70, 55.0),
        (80, 65.0),
    ];
    assert_eq!(got.len(), 8, "the averager should output one value per sample, got {got:?}");
    for ((t, a), (wt, wa)) in got.iter().zip(want.iter()) {
        assert_eq!(t, wt, "timestamps must pass through unchanged");
        assert!((a - wa).abs() < 1e-3, "at {t} ms the 4-sample mean should be {wa}, got {a}");
    }
    assert_eq!(ch.len(), 0, "every sample should have been consumed");
}

#[test]
fn debounced_button_counts_real_presses_only() {
    let button = bouncy_button();
    let mut ex = Executor::new();
    let presses = Channel::new(8);
    ex.spawn(button_task(button.clone(), 20, presses.clone()));
    ex.run_until(2_000);
    let got = drain(&presses);

    let mut raw = Vec::new();
    let mut counted = Vec::new();
    for t in (0..1_000u64).step_by(2) {
        raw.push(if button.level_at(t) { 1.0 } else { 0.0 });
        counted.push(got.iter().filter(|&&p| p + 20 <= t).count() as f32 * 0.5 + 1.5);
    }
    viz(
        "2_button",
        format!(
            r#"{{"kind":"plot","title":"BOOT button on GPIO9: 6 raw falling edges, your debouncer counted {}","xLabel":"time (2 ms steps)","series":[{{"name":"GPIO9 level (1 = released)","data":[{}],"step":true}},{{"name":"presses counted (offset, 0.5 per press)","data":[{}],"step":true}}]}}"#,
            got.len(),
            join(&raw),
            join(&counted)
        ),
    );
    assert_eq!(
        got,
        vec![100, 700],
        "two real presses (at 100 and 700 ms); bounce at 100/300 ms and the 5 ms glitch at 500 ms must be ignored"
    );
}

#[test]
fn held_button_counts_once() {
    let mut ex = Executor::new();
    let presses = Channel::new(8);
    let held = ButtonPin::new(true, &[(100, false), (101, true), (102, false)]); // never released
    ex.spawn(button_task(held, 20, presses.clone()));
    ex.run_until(10_000);
    assert_eq!(drain(&presses), vec![100], "a button held down is one press, not a stream of presses");
}

#[test]
fn tasks_run_concurrently_without_disturbing_each_other() {
    let mut ex = Executor::new();
    let samples = Channel::new(4);
    let presses = Channel::new(8);
    let out = Rc::new(RefCell::new(Vec::new()));
    // a 1 kHz-ish signal sampled at 100 Hz (deterministic triangle wave)
    let mut k = 0u16;
    let read = move || {
        k += 1;
        let p = k % 20;
        if p < 10 { 2000 + p * 100 } else { 4000 - p * 100 }
    };
    ex.spawn(sample_task(10, 100, read, samples.clone()));
    ex.spawn(averager_task(samples.clone(), 5, 100, out.clone()));
    ex.spawn(button_task(bouncy_button(), 20, presses.clone()));
    ex.run_until(5_000);
    let out = out.borrow();
    assert_eq!(out.len(), 100, "all 100 samples must reach the averager while the button task runs");
    for (i, (t, _)) in out.iter().enumerate() {
        assert_eq!(*t, 10 * (i as u64 + 1), "sample {i} is off the 10 ms grid");
    }
    assert_eq!(drain(&presses), vec![100, 700], "button presses must still be detected");
}
