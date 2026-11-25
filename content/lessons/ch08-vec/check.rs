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

#[test]
fn new_buffer_is_empty_with_compile_time_capacity() {
    let rb: RingBuffer<8> = RingBuffer::new();
    assert_eq!(rb.len(), 0, "a new buffer holds no samples");
    assert!(rb.is_empty(), "a new buffer is empty");
    assert!(!rb.is_full(), "a new buffer is not full");
    assert_eq!(rb.capacity(), 8, "capacity() must return N");
    assert_eq!(rb.to_vec(), Vec::<u16>::new(), "to_vec() of an empty buffer is an empty Vec");
    assert_eq!(rb.mean(), None, "the mean of no samples is None, not NaN");
}

#[test]
fn push_fills_until_full_without_overwriting() {
    let mut rb: RingBuffer<4> = RingBuffer::new();
    for (i, s) in [100u16, 200, 300, 400].into_iter().enumerate() {
        assert_eq!(rb.push(s), None, "push #{} into a non-full buffer must return None", i + 1);
    }
    assert_eq!(rb.len(), 4);
    assert!(rb.is_full(), "4 samples in a RingBuffer<4> → full");
    assert_eq!(rb.to_vec(), vec![100, 200, 300, 400], "oldest → newest order");
}

#[test]
fn push_when_full_overwrites_the_oldest() {
    let mut rb: RingBuffer<4> = RingBuffer::new();
    for s in 1..=4u16 {
        rb.push(s);
    }
    assert_eq!(rb.push(5), Some(1), "pushing into a full buffer returns the overwritten oldest sample");
    assert_eq!(rb.push(6), Some(2), "the next push overwrites the next-oldest");
    assert_eq!(rb.len(), 4, "len stays at capacity once full");
    assert_eq!(rb.to_vec(), vec![3, 4, 5, 6], "after pushing 1..=6 into capacity 4, the last four remain, oldest first");
    for s in 7..=13u16 {
        rb.push(s);
    }
    assert_eq!(rb.to_vec(), vec![10, 11, 12, 13], "wrap-around must keep working for many laps");
}

#[test]
fn pop_oldest_removes_in_fifo_order() {
    let mut rb: RingBuffer<3> = RingBuffer::new();
    assert_eq!(rb.pop_oldest(), None, "popping an empty buffer gives None");
    for s in [10u16, 20, 30, 40] {
        rb.push(s); // 10 gets overwritten
    }
    assert_eq!(rb.pop_oldest(), Some(20), "oldest surviving sample comes out first");
    assert_eq!(rb.len(), 2);
    rb.push(50);
    assert_eq!(rb.to_vec(), vec![30, 40, 50], "push after pop appends at the newest end");
    assert_eq!(rb.pop_oldest(), Some(30));
    assert_eq!(rb.pop_oldest(), Some(40));
    assert_eq!(rb.pop_oldest(), Some(50));
    assert_eq!(rb.pop_oldest(), None, "everything popped → None");
    assert!(rb.is_empty());
}

#[test]
fn mean_uses_only_valid_samples_and_does_not_overflow() {
    let mut rb: RingBuffer<16> = RingBuffer::new();
    rb.push(1000);
    rb.push(2000);
    assert_eq!(rb.mean(), Some(1500.0), "mean of 2 samples must ignore the 14 unused (zero) slots");
    for _ in 0..16 {
        rb.push(4095);
    }
    assert_eq!(rb.mean(), Some(4095.0), "16 × 4095 overflows u16 — sum in u32");
}

#[test]
fn ring_buffer_smooths_a_noisy_adc_signal() {
    // 12-bit ADC: a slow step from 1000 to 3000 counts with ±200 counts of noise
    let mut rng = Lcg(3);
    let mut rb: RingBuffer<16> = RingBuffer::new();
    let (mut raw, mut smooth) = (Vec::new(), Vec::new());
    for i in 0..300 {
        let ideal = if i < 120 { 1000.0 } else { 3000.0 };
        let s = (ideal + 400.0 * rng.next()) as u16;
        rb.push(s);
        raw.push(s as f32);
        smooth.push(rb.mean().unwrap_or(0.0));
    }
    viz(
        "1_adc",
        format!(
            r#"{{"kind":"plot","title":"12-bit ADC with your RingBuffer<16> moving average","xLabel":"sample","yLabel":"ADC counts","series":[{{"name":"raw","data":[{}]}},{{"name":"mean of last 16","data":[{}]}}]}}"#,
            join(&raw),
            join(&smooth)
        ),
    );
    let settled = smooth[100];
    assert!((settled - 1000.0).abs() < 80.0, "before the step the average should sit near 1000, got {settled:.1}");
    let settled = smooth[299];
    assert!((settled - 3000.0).abs() < 80.0, "after the step the average should sit near 3000, got {settled:.1}");
    assert!(smooth[127] > 1500.0 && smooth[127] < 2500.0, "8 samples after the step, half the window is new: expect ~2000, got {:.1}", smooth[127]);
}

#[test]
fn decimate_averages_groups_and_drops_the_tail() {
    assert_eq!(decimate(&[10, 20, 30, 40, 50], 2), vec![15, 35], "the incomplete last group [50] is dropped");
    assert_eq!(decimate(&[1, 2, 3, 4, 5, 6], 3), vec![2, 5]);
    assert_eq!(decimate(&[7, 8], 1), vec![7, 8], "factor 1 returns the samples unchanged");
    assert_eq!(decimate(&[1, 2], 4), Vec::<u16>::new(), "fewer samples than one group → empty");
    assert_eq!(decimate(&[1, 2, 3], 0), Vec::<u16>::new(), "factor 0 → empty Vec, not a division by zero");
    assert_eq!(decimate(&[4095, 4095, 4095, 4095], 4), vec![4095], "sum in u32 to avoid overflow");
    assert_eq!(decimate(&[1, 2], 2), vec![1], "integer average rounds down");
}

#[test]
fn decimate_1khz_to_100hz() {
    let samples: Vec<u16> = (0..1000).map(|i| (i % 10) as u16 * 100).collect();
    let out = decimate(&samples, 10);
    assert_eq!(out.len(), 100, "1000 samples at 1 kHz → 100 samples at 100 Hz");
    assert!(out.iter().all(|&s| s == 450), "each group 0,100,…,900 averages to 450");
}
