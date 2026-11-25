use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::thread;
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

/// Deterministic pseudo-random noise in [-0.5, 0.5)
struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32 - 0.5
    }
}

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn stats_starts_empty_and_adds_readings() {
    let mut s = Stats::new();
    assert_eq!(s.count, 0);
    assert_eq!(s.mean(), None, "an empty summary has no mean");
    for x in [2048, 1990, 2105, -12] {
        s.add(x);
    }
    assert_eq!(s.count, 4, "four readings added");
    assert_eq!(s.sum, 2048 + 1990 + 2105 - 12, "sum of the readings");
    assert_eq!((s.min, s.max), (-12, 2105), "min/max must track the extremes");
    assert_eq!(s.mean(), Some(6131.0 / 4.0));
}

#[test]
fn stats_sum_does_not_overflow_i32() {
    let mut s = Stats::new();
    for _ in 0..4 {
        s.add(i32::MAX);
    }
    assert_eq!(s.sum, 4 * i32::MAX as i64, "sum is i64: four i32::MAX readings must not overflow");
}

#[test]
fn merge_combines_summaries() {
    let mut a = Stats::new();
    let mut b = Stats::new();
    let mut all = Stats::new();
    for x in [10, 20, 30] {
        a.add(x);
        all.add(x);
    }
    for x in [-5, 50] {
        b.add(x);
        all.add(x);
    }
    let mut m = a;
    m.merge(&b);
    assert_eq!(m, all, "merge(a, b) must equal adding every reading to one Stats");

    let before = a;
    a.merge(&Stats::new());
    assert_eq!(a, before, "merging an empty Stats must change nothing");

    let mut e = Stats::new();
    e.merge(&b);
    assert_eq!(e, b, "merging into an empty Stats copies the other one");
}

#[test]
fn threads_accumulate_exact_totals_through_arc_mutex() {
    let mut rng = Lcg(2024);
    let batches: Vec<Vec<i32>> = (0..8)
        .map(|_| (0..1000).map(|_| 2048 + (rng.next() * 400.0) as i32).collect())
        .collect();
    let mut expected = Stats::new();
    for x in batches.iter().flatten() {
        expected.add(*x);
    }

    let shared = Arc::new(Mutex::new(Stats::new()));
    let handles = spawn_accumulators(Arc::clone(&shared), batches);
    assert_eq!(handles.len(), 8, "one thread per batch");
    for h in handles {
        h.join().expect("an accumulator thread panicked");
    }
    assert_eq!(
        Arc::strong_count(&shared),
        1,
        "after join, every thread must have dropped its Arc clone (only the test's handle is left)"
    );
    let got = *shared.lock().unwrap();
    assert_eq!(got, expected, "8 threads × 1000 readings: totals must be exact");
}

#[test]
fn event_counter_counts_from_many_threads() {
    assert_send_sync::<EventCounter>();
    let counter = Arc::new(EventCounter::new());
    assert_eq!(counter.get(), 0, "a new counter starts at 0");

    let handles: Vec<_> = (0..8)
        .map(|_| {
            let c = Arc::clone(&counter);
            thread::spawn(move || (0..2000).map(|_| c.record()).collect::<Vec<u32>>())
        })
        .collect();
    let mut returned = Vec::new();
    for h in handles {
        returned.extend(h.join().unwrap());
    }
    assert_eq!(counter.get(), 16_000, "8 threads × 2000 events: no event may be lost");
    let unique: HashSet<u32> = returned.iter().copied().collect();
    assert_eq!(
        unique.len(),
        16_000,
        "record() must return a different total to every caller (use one fetch_add, not load + store)"
    );
    assert_eq!(unique.iter().min(), Some(&1), "record() returns the NEW total, so the first call returns 1");
    assert_eq!(unique.iter().max(), Some(&16_000));
}

#[test]
fn event_counter_take_resets() {
    let c = EventCounter::new();
    for _ in 0..5 {
        c.record();
    }
    assert_eq!(c.take(), 5, "take returns the total so far");
    assert_eq!(c.get(), 0, "and resets it to 0");
    assert_eq!(c.record(), 1, "counting restarts from 0 after take");
}

#[test]
fn spawn_worker_runs_any_send_job() {
    let samples: Vec<f32> = (0..256).map(|i| (i as f32 * 0.1).sin()).collect();
    let h = spawn_worker(samples, |s: Vec<f32>| s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32);
    let power = h.join().unwrap();
    assert!((power - 0.5).abs() < 0.05, "mean power of a sine ≈ 0.5, got {power}");

    let main_id = thread::current().id();
    let worker_id = spawn_worker((), |_| thread::current().id()).join().unwrap();
    assert_ne!(worker_id, main_id, "spawn_worker must run the job on a new thread");

    let shared = Arc::new(Mutex::new(Stats::new()));
    let s2 = Arc::clone(&shared);
    spawn_worker(s2, |s| s.lock().unwrap().add(42)).join().unwrap();
    assert_eq!(shared.lock().unwrap().count, 1, "an Arc<Mutex<Stats>> is Send + 'static too");
}

#[test]
fn per_channel_stats_from_a_simulated_monitor() {
    // 4 ECG-like channels with different offsets, processed in parallel
    let channels: Vec<Vec<i32>> = (0..4)
        .map(|ch| {
            let mut rng = Lcg(100 + ch);
            (0..500)
                .map(|i| {
                    let t = i as f32 / 250.0;
                    let beat = (-((t * 1.2).fract() - 0.3).powi(2) / 0.0008).exp();
                    (1000.0 * ch as f32 + 800.0 * beat + 40.0 * rng.next()) as i32
                })
                .collect()
        })
        .collect();
    let per_channel: Vec<Arc<Mutex<Stats>>> = (0..4).map(|_| Arc::new(Mutex::new(Stats::new()))).collect();
    let mut handles = Vec::new();
    for (ch, data) in channels.iter().enumerate() {
        let halves = vec![data[..250].to_vec(), data[250..].to_vec()];
        handles.extend(spawn_accumulators(Arc::clone(&per_channel[ch]), halves));
    }
    for h in handles {
        h.join().unwrap();
    }
    let means: Vec<f32> = per_channel.iter().map(|s| s.lock().unwrap().mean().unwrap() as f32).collect();
    let series: Vec<String> = channels
        .iter()
        .enumerate()
        .map(|(ch, d)| {
            let f: Vec<f32> = d.iter().map(|&x| x as f32).collect();
            format!(r#"{{"name":"ch{ch} (mean {:.0})","data":[{}]}}"#, means[ch], join(&f))
        })
        .collect();
    viz(
        "1_channels",
        format!(
            r#"{{"kind":"plot","title":"4 channels, 8 threads, one Arc<Mutex<Stats>> per channel","xLabel":"sample (4 ms)","yLabel":"ADC counts","series":[{}]}}"#,
            series.join(",")
        ),
    );
    for (ch, data) in channels.iter().enumerate() {
        let mut expected = Stats::new();
        data.iter().for_each(|&x| expected.add(x));
        assert_eq!(*per_channel[ch].lock().unwrap(), expected, "channel {ch}: totals must be exact");
    }
}
