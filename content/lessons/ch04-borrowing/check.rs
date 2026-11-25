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

fn as_f32(v: &[i16]) -> Vec<f32> {
    v.iter().map(|&x| x as f32).collect()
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
fn min_max_finds_the_extremes() {
    let ecg = vec![120, -45, 980, 110];
    assert_eq!(min_max(&ecg), (-45, 980));
    assert_eq!(ecg.len(), 4, "the caller still owns its buffer after lending it");
    assert_eq!(min_max(&vec![7]), (7, 7), "one sample is both min and max");
    assert_eq!(min_max(&vec![-3, -9, -1]), (-9, -1), "all-negative buffers work too");
}

#[test]
fn min_max_of_empty_buffer_is_zero() {
    assert_eq!(min_max(&Vec::new()), (0, 0), "empty buffer → (0, 0), not a panic");
}

#[test]
fn mean_of_samples() {
    assert_eq!(mean(&vec![1, 2, 3, 4]), 2.5);
    assert_eq!(mean(&vec![-100, 100]), 0.0);
    assert_eq!(mean(&Vec::new()), 0.0, "empty buffer → 0.0, not NaN");
}

#[test]
fn mean_does_not_overflow() {
    assert_eq!(mean(&vec![30_000; 1000]), 30_000.0, "the sum (30 million) doesn't fit in an i16: accumulate in i32 or i64");
    assert_eq!(mean(&vec![i16::MIN, i16::MAX]), -0.5, "extreme values must not overflow");
}

#[test]
fn calibrate_corrects_offset_and_gain_in_place() {
    let mut adc = vec![2048, 2148, 1948];
    calibrate(&mut adc, 2048, 1.5);
    assert_eq!(adc, vec![0, 150, -150], "(old - 2048) × 1.5");

    let mut adc = vec![2051, 2050];
    calibrate(&mut adc, 2048, 0.5);
    assert_eq!(adc, vec![2, 1], "results are rounded: 1.5 → 2, 1.0 → 1");
}

#[test]
fn calibrate_saturates_at_i16_limits() {
    let mut adc = vec![30_000, -30_000, 100];
    calibrate(&mut adc, 0, 2.0);
    assert_eq!(adc, vec![32_767, -32_768, 200], "60 000 and -60 000 don't fit in i16: saturate");

    let mut adc = vec![30_000];
    calibrate(&mut adc, -10_000, 1.0);
    assert_eq!(adc, vec![32_767], "30 000 - (-10 000) = 40 000 overflows i16 before the gain: compute in f32");
}

#[test]
fn remove_baseline_centres_the_signal() {
    // PPG riding on a 1500-count DC offset, with noise
    let mut rng = Lcg(3);
    let raw: Vec<i16> = (0..200)
        .map(|i| {
            let phase = (i as f32 / 75.0).fract();
            let pulse = 400.0 * (-((phase - 0.2) * (phase - 0.2)) / 0.005).exp();
            (1500.0 + pulse + 20.0 * rng.next()) as i16
        })
        .collect();
    let mut centred = raw.clone();
    remove_baseline(&mut centred);
    viz(
        "1_baseline",
        format!(
            r#"{{"kind":"plot","title":"remove_baseline(&mut buf): the same buffer, before and after","xLabel":"sample","yLabel":"ADC counts","series":[{{"name":"raw","data":[{}]}},{{"name":"after remove_baseline","data":[{}]}}],"hlines":[{{"y":0,"label":"0"}}]}}"#,
            join(&as_f32(&raw)),
            join(&as_f32(&centred))
        ),
    );
    let m = mean(&centred);
    assert!(m.abs() <= 0.5, "after removing the baseline the mean should be ~0, got {m:.2}");
    let shift = raw[0] - centred[0];
    for i in 0..raw.len() {
        assert_eq!(raw[i] - centred[i], shift, "every sample must be shifted by the same amount (sample {i})");
    }

    let mut empty: Vec<i16> = Vec::new();
    remove_baseline(&mut empty);
    assert!(empty.is_empty(), "an empty buffer stays empty");
}

#[test]
fn swap_buffers_ping_pongs_without_copying() {
    let mut ready = Vec::with_capacity(64);
    ready.extend([1, 2, 3]); // already processed by the CPU
    let mut filling = vec![7, 8, 9, 10]; // just filled by the DMA
    let old_ready_ptr = ready.as_ptr();
    let old_filling_ptr = filling.as_ptr();

    swap_buffers(&mut ready, &mut filling);

    assert_eq!(ready, vec![7, 8, 9, 10], "the CPU now processes the freshly filled samples");
    assert!(filling.is_empty(), "the buffer handed back to the DMA must be emptied");
    assert_eq!(ready.as_ptr(), old_filling_ptr, "the samples must not be copied: swap the vectors");
    assert_eq!(filling.as_ptr(), old_ready_ptr, "the DMA reuses the old ready buffer's memory");
    assert!(filling.capacity() >= 64, "clear() keeps the allocation, so the DMA can refill it without allocating");
}
