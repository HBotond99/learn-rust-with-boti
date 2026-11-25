use std::collections::HashSet;
use std::sync::Mutex;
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

/// Synthetic EMG: background noise with two muscle-contraction bursts, 1 kHz, 1 s
fn emg() -> Vec<f32> {
    let mut rng = Lcg(16);
    (0..1000)
        .map(|i| {
            let burst = if (200..400).contains(&i) {
                1.0
            } else if (650..800).contains(&i) {
                0.6
            } else {
                0.05
            };
            burst * 2.0 * rng.next()
        })
        .collect()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn block_stats_computes_rms_and_peak() {
    let s = block_stats(3, &[3.0, -4.0]);
    assert_eq!(s.index, 3, "index must be passed through");
    assert!(close(s.rms, 12.5f32.sqrt()), "rms of [3, -4] is √12.5 ≈ 3.536, got {}", s.rms);
    assert!(close(s.peak, 4.0), "peak is the largest |x|: 4.0, got {}", s.peak);
    let e = block_stats(0, &[]);
    assert_eq!((e.rms, e.peak), (0.0, 0.0), "an empty block gives rms 0 and peak 0 (no NaN)");
}

#[test]
fn pipeline_returns_one_result_per_block_in_order() {
    let samples: Vec<f32> = (0..10).map(|i| i as f32).collect();
    let out = run_pipeline(samples.clone(), 4);
    assert_eq!(out.len(), 3, "10 samples in blocks of 4 → 3 blocks (the last one has 2)");
    let idx: Vec<usize> = out.iter().map(|b| b.index).collect();
    assert_eq!(idx, vec![0, 1, 2], "results must be sorted by block index");
    for b in &out {
        let lo = b.index * 4;
        let hi = (lo + 4).min(10);
        let expected = block_stats(b.index, &samples[lo..hi]);
        assert!(close(b.rms, expected.rms), "block {}: rms {} ≠ {}", b.index, b.rms, expected.rms);
        assert!(close(b.peak, expected.peak), "block {}: peak {} ≠ {}", b.index, b.peak, expected.peak);
    }
    assert!(close(out[2].peak, 9.0), "the short last block [8, 9] must not be dropped");
}

#[test]
fn pipeline_handles_edge_cases() {
    assert!(run_pipeline(vec![1.0, 2.0], 0).is_empty(), "block_size 0 → empty result");
    assert!(run_pipeline(Vec::new(), 8).is_empty(), "no samples → no blocks");
}

#[test]
fn pipeline_extracts_emg_envelope() {
    let signal = emg();
    let out = run_pipeline(signal.clone(), 50);
    assert_eq!(out.len(), 20, "1000 samples / 50 = 20 blocks");
    let mut envelope = Vec::new();
    for b in &out {
        envelope.extend(std::iter::repeat_n(b.rms, 50));
    }
    viz(
        "1_emg",
        format!(
            r#"{{"kind":"plot","title":"EMG at 1 kHz → your pipeline's RMS envelope (50-sample blocks)","xLabel":"sample (1 ms)","series":[{{"name":"raw EMG (mV)","data":[{}]}},{{"name":"RMS per block","data":[{}],"step":true}}]}}"#,
            join(&signal),
            join(&envelope)
        ),
    );
    let quiet = out[0].rms;
    let active = out[5].rms;
    assert!(active > 5.0 * quiet, "contraction block rms {active:.3} should be ≫ rest rms {quiet:.3}");
}

#[test]
fn merge_sensors_collects_every_reading_sorted() {
    let sensors = vec![vec![100, 101, 102], vec![200, 201], vec![300, 301, 302, 303]];
    let all = merge_sensors(sensors);
    assert_eq!(all.len(), 9, "3 + 2 + 4 readings must all arrive (did you drop the original sender?)");
    let expected = vec![
        Reading { sensor: 0, seq: 0, value: 100 },
        Reading { sensor: 1, seq: 0, value: 200 },
        Reading { sensor: 2, seq: 0, value: 300 },
        Reading { sensor: 0, seq: 1, value: 101 },
        Reading { sensor: 1, seq: 1, value: 201 },
        Reading { sensor: 2, seq: 1, value: 301 },
        Reading { sensor: 0, seq: 2, value: 102 },
        Reading { sensor: 2, seq: 2, value: 302 },
        Reading { sensor: 2, seq: 3, value: 303 },
    ];
    assert_eq!(all, expected, "readings must be sorted by (seq, sensor)");
    assert!(merge_sensors(Vec::new()).is_empty(), "no sensors → no readings, and no hang");
}

#[test]
fn parallel_rows_visits_every_row_with_its_global_index() {
    let (w, h) = (5, 7);
    let mut img = vec![0u8; w * h];
    let strips = parallel_rows(&mut img, w, 3, |y, row| {
        assert_eq!(row.len(), 5, "each row slice must be exactly `width` pixels");
        for px in row.iter_mut() {
            *px = y as u8 * 10;
        }
    });
    assert_eq!(strips, 3, "7 rows, 3 threads → strips of 3, 3, 1 rows");
    for y in 0..h {
        assert!(
            img[y * w..(y + 1) * w].iter().all(|&p| p == y as u8 * 10),
            "row {y} should be filled with {} (f must receive the global row index)",
            y * 10
        );
    }
}

#[test]
fn parallel_rows_really_uses_separate_threads() {
    let main_id = thread::current().id();
    let seen = Mutex::new(HashSet::new());
    let mut img = vec![0u8; 16 * 8];
    let strips = parallel_rows(&mut img, 16, 4, |_, _| {
        seen.lock().unwrap().insert(thread::current().id());
    });
    let seen = seen.into_inner().unwrap();
    assert_eq!(strips, 4, "8 rows, 4 threads → 4 strips");
    assert_eq!(seen.len(), 4, "expected 4 distinct worker threads, saw {}", seen.len());
    assert!(!seen.contains(&main_id), "rows must be processed in spawned threads, not the caller");

    let mut small = vec![0u8; 3 * 2];
    assert_eq!(parallel_rows(&mut small, 3, 10, |_, _| {}), 2, "more threads than rows → one strip per row");
    assert_eq!(parallel_rows(&mut small, 3, 0, |_, _| {}), 1, "0 threads is clamped to 1");
    assert_eq!(parallel_rows(&mut [], 3, 4, |_, _| {}), 0, "empty image → 0 strips");
}

#[test]
fn parallel_rows_thresholds_a_test_image() {
    let (w, h) = (32, 32);
    let input: Vec<u8> = (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as f32 - 15.5, (i / w) as f32 - 15.5);
            let r = (x * x + y * y).sqrt();
            (255.0 * (1.0 - r / 22.0).max(0.0)) as u8
        })
        .collect();
    let mut out = input.clone();
    parallel_rows(&mut out, w, 4, |_, row| {
        for px in row.iter_mut() {
            *px = if *px > 128 { 255 } else { 0 };
        }
    });
    let px = |v: &[u8]| v.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(",");
    viz(
        "2_strips",
        format!(
            r#"{{"kind":"images","title":"Threshold at 128, 4 scoped threads × 8 rows","images":[{{"label":"input","width":32,"height":32,"pixels":[{}]}},{{"label":"thresholded","width":32,"height":32,"pixels":[{}]}}]}}"#,
            px(&input),
            px(&out)
        ),
    );
    let expected: Vec<u8> = input.iter().map(|&p| if p > 128 { 255 } else { 0 }).collect();
    assert_eq!(out, expected, "every pixel in every strip must be thresholded");
}
