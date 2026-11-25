use std::sync::atomic::Ordering;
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

/// Synthetic 2-lead ECG, 250 Hz, 2 s, interleaved [I0, II0, I1, II1, ...], in µV
fn interleaved_ecg() -> Vec<i16> {
    let mut out = Vec::new();
    for i in 0..500 {
        let t = i as f32 / 250.0;
        let phase = (t * 1.25).fract(); // 75 bpm
        let g = |mu: f32, s: f32| (-((phase - mu) * (phase - mu)) / (2.0 * s * s)).exp();
        let beat = 0.15 * g(0.2, 0.025) + g(0.3, 0.008) - 0.2 * g(0.33, 0.01) + 0.3 * g(0.55, 0.04);
        out.push((beat * 700.0) as i16); // lead I: smaller amplitude
        out.push((beat * 1200.0) as i16); // lead II: larger R wave
    }
    out
}

#[test]
fn push_sample_appends_until_capacity() {
    let buf = Vec::new();
    let buf = push_sample(buf, 100, 4);
    let buf = push_sample(buf, 200, 4);
    assert_eq!(buf, vec![100, 200], "below capacity, samples are just appended in order");
}

#[test]
fn push_sample_drops_oldest_when_full() {
    let mut buf = Vec::new();
    for s in 1..=10u16 {
        buf = push_sample(buf, s, 4); // move in, move back out
    }
    assert_eq!(buf, vec![7, 8, 9, 10], "a 4-sample history keeps only the newest 4");

    let buf = push_sample(vec![1, 2, 3, 4, 5, 6], 7, 3);
    assert_eq!(buf, vec![5, 6, 7], "an over-full buffer is trimmed down to capacity");
}

#[test]
fn push_sample_with_zero_capacity_is_empty() {
    assert!(push_sample(vec![1, 2], 3, 0).is_empty(), "capacity 0 keeps nothing");
}

#[test]
fn checksum_returns_frame_unchanged() {
    let frame = vec![0xAA, 0x03, 0x10, 0x20, 0x30];
    let (sum, frame) = frame_checksum(frame);
    assert_eq!(sum, 0xAA ^ 0x03 ^ 0x10 ^ 0x20 ^ 0x30, "checksum is the XOR of all bytes");
    assert_eq!(frame, vec![0xAA, 0x03, 0x10, 0x20, 0x30], "the frame comes back unchanged");

    let (sum, frame) = frame_checksum(Vec::new());
    assert_eq!(sum, 0, "XOR over no bytes is 0");
    assert!(frame.is_empty());
}

#[test]
fn split_channels_deinterleaves_two_leads() {
    assert_eq!(
        split_channels(vec![1, -1, 2, -2, 3, -3]),
        (vec![1, 2, 3], vec![-1, -2, -3]),
        "even indices → lead I, odd indices → lead II"
    );

    let (lead_i, lead_ii) = split_channels(interleaved_ecg());
    let f = |v: &[i16]| v.iter().map(|&x| x as f32).collect::<Vec<f32>>();
    viz(
        "1_ecg",
        format!(
            r#"{{"kind":"plot","title":"Your split_channels(): two owned ECG leads from one interleaved buffer","xLabel":"sample (4 ms)","yLabel":"µV","series":[{{"name":"lead I","data":[{}]}},{{"name":"lead II","data":[{}]}}]}}"#,
            join(&f(&lead_i)),
            join(&f(&lead_ii))
        ),
    );
    assert_eq!(lead_i.len(), 500, "lead I gets half of the 1000 samples");
    assert_eq!(lead_ii.len(), 500, "lead II gets half of the 1000 samples");
    let max_i = *lead_i.iter().max().unwrap();
    let max_ii = *lead_ii.iter().max().unwrap();
    assert!(max_ii > max_i, "lead II has the larger R wave ({max_ii} vs {max_i} µV): are the channels swapped?");
}

#[test]
fn split_channels_handles_odd_and_empty_input() {
    assert_eq!(split_channels(vec![5, 6, 7]), (vec![5, 7], vec![6]), "odd length: the last sample goes to lead I");
    assert_eq!(split_channels(Vec::new()), (vec![], vec![]), "empty in, empty out");
}

#[test]
fn blink_toggles_and_returns_the_pin() {
    let led = OutputPin::new(8);
    let before = PINS_RESET.load(Ordering::SeqCst);
    let led = blink(led, 3);
    let led = blink(led, 2);
    assert_eq!(
        PINS_RESET.load(Ordering::SeqCst),
        before,
        "blink must hand the pin back, not drop it"
    );
    assert_eq!(led.number(), 8, "it's still GPIO8");
    assert_eq!(led.toggles(), 5, "3 + 2 toggles");
    assert!(led.is_high(), "an odd number of toggles from low ends high");
}

#[test]
fn release_drops_the_pin_exactly_once() {
    let led = blink(OutputPin::new(8), 1);
    let before = PINS_RESET.load(Ordering::SeqCst);
    let n = release(led);
    assert_eq!(n, 8, "release returns the pin number");
    assert_eq!(
        PINS_RESET.load(Ordering::SeqCst) - before,
        1,
        "the pin must be dropped (reset to its safe state) exactly once inside release()"
    );
}
