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

/// Synthetic ECG lead II, 250 Hz, 2 s, 75 bpm, in µV (first R-peak near sample 60)
fn ecg() -> Vec<i16> {
    (0..500)
        .map(|i| {
            let phase = (i as f32 / 250.0 * 1.25).fract();
            let g = |mu: f32, s: f32| (-((phase - mu) * (phase - mu)) / (2.0 * s * s)).exp();
            let beat = 0.15 * g(0.2, 0.025) + g(0.3, 0.008) - 0.2 * g(0.33, 0.01) + 0.3 * g(0.55, 0.04);
            (beat * 1200.0) as i16
        })
        .collect()
}

/// Index of `part` inside `whole`, if `part` is a slice of `whole`'s memory.
fn offset_in<T>(whole: &[T], part: &[T]) -> Option<usize> {
    let w = whole.as_ptr() as usize;
    let p = part.as_ptr() as usize;
    let size = std::mem::size_of::<T>();
    if p >= w && p + part.len() * size <= w + whole.len() * size {
        Some((p - w) / size)
    } else {
        None
    }
}

#[test]
fn moving_average_of_a_ramp() {
    let x = [1.0, 2.0, 3.0, 4.0, 5.0];
    assert_eq!(moving_average(&x, 2), vec![1.5, 2.5, 3.5, 4.5], "n − window + 1 = 4 outputs");
    assert_eq!(moving_average(&x, 5), vec![3.0], "window = whole buffer → one output");
    assert_eq!(moving_average(&x, 1), x.to_vec(), "a window of 1 changes nothing");
    assert_eq!(moving_average(&x[1..4], 3), vec![3.0], "works on a sub-slice too");
}

#[test]
fn moving_average_rejects_impossible_windows() {
    let x = [1.0, 2.0, 3.0];
    assert!(moving_average(&x, 0).is_empty(), "window 0 → empty (and no panic from windows(0))");
    assert!(moving_average(&x, 4).is_empty(), "window larger than the buffer → empty");
    assert!(moving_average(&[], 3).is_empty(), "empty input → empty output");
}

#[test]
fn moving_average_smooths_a_noisy_signal() {
    let mut rng = Lcg(11);
    let clean: Vec<f32> = (0..300).map(|i| (i as f32 * std::f32::consts::TAU / 100.0).sin()).collect();
    let noisy: Vec<f32> = clean.iter().map(|c| c + 0.6 * rng.next()).collect();
    let smooth = moving_average(&noisy, 9);
    assert_eq!(smooth.len(), 292, "300 samples, window 9 → 292 outputs");

    // output k is centred on input sample k + 4
    let rms = |a: &[f32], b: &[f32]| {
        (a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / a.len() as f32).sqrt()
    };
    let err_raw = rms(&noisy[4..296], &clean[4..296]);
    let err_smooth = rms(&smooth, &clean[4..296]);
    let mut shifted = vec![f32::NAN; 4];
    shifted.extend(&smooth);
    viz(
        "1_smooth",
        format!(
            r#"{{"kind":"plot","title":"moving_average(window 9): RMS error {err_raw:.3} → {err_smooth:.3}","xLabel":"sample","series":[{{"name":"noisy","data":[{}]}},{{"name":"smoothed","data":[{}]}}]}}"#,
            join(&noisy),
            join(&shifted)
        ),
    );
    assert!(
        err_smooth < 0.5 * err_raw,
        "the filter should at least halve the noise (raw {err_raw:.3}, filtered {err_smooth:.3})"
    );
}

#[test]
fn beat_window_returns_a_slice_around_the_first_r_peak() {
    let signal = ecg();
    let w = beat_window(&signal, 600, 25);
    let first_beat = &signal[..200];
    let peak = *first_beat.iter().max().unwrap();
    let peak_idx = first_beat.iter().position(|&s| s == peak).unwrap();

    let start = offset_in(&signal, w);
    let f = |v: &[i16]| v.iter().map(|&x| x as f32).collect::<Vec<f32>>();
    let mut marked = vec![f32::NAN; signal.len()];
    if let Some(s) = start {
        marked[s..s + w.len()].copy_from_slice(&f(w));
    }
    viz(
        "2_beat",
        format!(
            r#"{{"kind":"plot","title":"beat_window(): {} samples starting at {:?}","xLabel":"sample (4 ms)","yLabel":"µV","series":[{{"name":"ECG","data":[{}]}},{{"name":"your slice","data":[{}]}}],"hlines":[{{"y":600,"label":"threshold"}}]}}"#,
            w.len(),
            start,
            join(&f(&signal)),
            join(&marked)
        ),
    );
    assert!(start.is_some(), "the result must be a slice INTO the ECG buffer, not a copy");
    assert_eq!(w.len(), 51, "half_width 25 → 25 + 1 + 25 samples");
    assert_eq!(w[25], peak, "the R-peak must be in the middle of the window");
    assert_eq!(start, Some(peak_idx - 25), "the window must be centred on the first R-peak (sample {peak_idx})");
}

#[test]
fn beat_window_clips_at_the_edges() {
    let start_peak = [900, 800, 100, 0, 0, 0, 0];
    assert_eq!(beat_window(&start_peak, 500, 3), &[900, 800, 100, 0], "a peak at sample 0: the window can't start before 0");

    let end_peak = [0, 0, 0, 700, 900];
    assert_eq!(beat_window(&end_peak, 500, 2), &[0, 700, 900], "climb from 700 to 900; the window can't run past the end");

    let plateau = [0, 700, 900, 900, 100];
    assert_eq!(beat_window(&plateau, 500, 1), &[700, 900, 900], "climb only while the next sample is strictly greater");
}

#[test]
fn beat_window_without_a_beat_is_empty() {
    assert!(beat_window(&[100, 200, 300], 500, 10).is_empty(), "nothing above threshold → empty slice");
    assert!(beat_window(&[500, 500], 500, 1).is_empty(), "equal to threshold is not above it");
    assert!(beat_window(&[], 0, 1).is_empty(), "empty ECG → empty slice");
}

#[test]
fn split_header_from_payload() {
    let frame = [0xAA, 0x05, 0x10, 0x20, 0x30];
    let (h, p) = split_header(&frame, 2);
    assert_eq!(h, &[0xAA, 0x05], "header = first 2 bytes");
    assert_eq!(p, &[0x10, 0x20, 0x30], "payload = the rest");
    assert_eq!(offset_in(&frame, p), Some(2), "the payload must be a view into the frame, starting at byte 2");

    assert_eq!(split_header(&frame, 0), (&[][..], &frame[..]), "header length 0 → everything is payload");
    assert_eq!(split_header(&frame, 5), (&frame[..], &[][..]), "exactly the header → empty payload");
    assert_eq!(split_header(&frame, 9), (&frame[..], &[][..]), "frame too short → whole frame as header, no panic");
}

#[test]
fn command_name_is_the_first_word() {
    assert_eq!(command_name("  SET kp=1.20\r\n"), "SET");
    assert_eq!(command_name("STOP\r\n"), "STOP", "\\r\\n ends the word");
    assert_eq!(command_name("\tGET\trate"), "GET", "tabs are whitespace too");
    assert_eq!(command_name("RESET"), "RESET", "a single word is the whole line");
    assert_eq!(command_name("   "), "", "only whitespace → empty");
    assert_eq!(command_name(""), "", "empty line → empty");

    let line = String::from("  CAL 2.500\n");
    let cmd = command_name(&line);
    assert!(
        line.as_bytes().as_ptr_range().contains(&cmd.as_ptr()),
        "the result must be a &str slice of the input line, not a new String"
    );
}

#[test]
fn remove_dc_changes_only_the_given_part() {
    let mut buf = [5.0f32; 300];
    for i in 100..200 {
        buf[i] = 2.0 + (i as f32 * 0.3).sin();
    }
    let original = buf;
    remove_dc(&mut buf[100..200]);
    let block = &buf[100..200];
    let mean = block.iter().sum::<f32>() / block.len() as f32;
    assert!(mean.abs() < 1e-3, "the block's mean must be ~0 afterwards, got {mean}");
    let shift = original[100] - buf[100];
    assert!((shift - 2.0).abs() < 0.1, "the block sits around 2.0, so about 2.0 should be subtracted, got {shift}");
    for i in 100..200 {
        assert!(
            ((original[i] - buf[i]) - shift).abs() < 1e-4,
            "every sample in the block must be shifted by the same mean (sample {i})"
        );
    }
    assert!(buf[..100].iter().all(|&x| x == 5.0), "samples before the slice must be untouched");
    assert!(buf[200..].iter().all(|&x| x == 5.0), "samples after the slice must be untouched");

    let mut empty: [f32; 0] = [];
    remove_dc(&mut empty); // must not panic
}
