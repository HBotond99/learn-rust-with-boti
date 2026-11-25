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

fn join_u8(v: &[u8]) -> String {
    v.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(",")
}

/// Deterministic pseudo-random noise in [-0.5, 0.5)
struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32 - 0.5
    }
}

fn close(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() < tol
}

/// 32×32 test pattern: bright disk on a horizontal gradient, plus sensor noise
fn test_image() -> Vec<u8> {
    let mut rng = Lcg(3);
    let mut img = Vec::with_capacity(32 * 32);
    for y in 0..32 {
        for x in 0..32 {
            let (dx, dy) = (x as f32 - 16.0, y as f32 - 15.0);
            let base = if dx * dx + dy * dy < 100.0 { 210.0 } else { 30.0 + 2.5 * x as f32 };
            img.push((base + 40.0 * rng.next()).clamp(0.0, 255.0) as u8);
        }
    }
    img
}

const BOX: [[i32; 3]; 3] = [[1, 1, 1], [1, 1, 1], [1, 1, 1]];
const IDENTITY: [[i32; 3]; 3] = [[0, 0, 0], [0, 1, 0], [0, 0, 0]];
const SHARPEN: [[i32; 3]; 3] = [[0, -1, 0], [-1, 5, -1], [0, -1, 0]];

#[test]
fn fir_computes_weighted_window_sums() {
    let avg = fir(&[1.0, 2.0, 3.0, 4.0, 5.0], &[1.0 / 3.0; 3]);
    assert_eq!(avg.len(), 3, "5 samples, 3 taps → 5 - 3 + 1 = 3 outputs");
    for (got, want) in avg.iter().zip([2.0, 3.0, 4.0]) {
        assert!(close(*got, want, 1e-5), "moving average of [1..5] should be [2, 3, 4], got {avg:?}");
    }
    let diff = fir(&[1.0, 4.0, 9.0, 16.0], &[1.0, -1.0]);
    assert_eq!(diff, vec![-3.0, -5.0, -7.0], "w[0]*taps[0] + w[1]*taps[1]: 1-4, 4-9, 9-16");
}

#[test]
fn fir_handles_empty_and_too_long_taps() {
    assert!(fir(&[1.0, 2.0, 3.0], &[]).is_empty(), "no taps → empty output (and no panic)");
    assert!(fir(&[1.0, 2.0], &[0.5; 3]).is_empty(), "more taps than samples → empty output");
    assert_eq!(fir(&[7.0], &[2.0]), vec![14.0], "one tap is just a gain");
}

#[test]
fn fir_smooths_a_noisy_sine() {
    // 5 Hz sine sampled at 200 Hz, plus heavy noise
    let mut rng = Lcg(11);
    let clean: Vec<f32> = (0..200).map(|n| (2.0 * std::f32::consts::PI * 5.0 * n as f32 / 200.0).sin()).collect();
    let noisy: Vec<f32> = clean.iter().map(|c| c + 0.8 * rng.next()).collect();
    let taps = [1.0 / 9.0; 9];
    let filtered = fir(&noisy, &taps);
    assert_eq!(filtered.len(), 192, "200 samples, 9 taps → 192 outputs");

    // a 9-tap moving average delays the signal by 4 samples
    let err = |sig: &[f32], offset: usize| {
        let e: f32 = sig.iter().zip(&clean[offset..]).map(|(s, c)| (s - c) * (s - c)).sum();
        (e / sig.len() as f32).sqrt()
    };
    let raw_err = err(&noisy[4..196], 4);
    let fir_err = err(&filtered, 4);
    viz(
        "1_fir",
        format!(
            r#"{{"kind":"plot","title":"9-tap moving average with your fir(): error {raw_err:.3} → {fir_err:.3} (RMS)","xLabel":"sample (5 ms)","series":[{{"name":"noisy input","data":[{}]}},{{"name":"FIR output","data":[{}]}},{{"name":"clean sine","data":[{}]}}]}}"#,
            join(&noisy[4..196]),
            join(&filtered),
            join(&clean[4..196])
        ),
    );
    assert!(fir_err < 0.6 * raw_err, "the filter should cut the error clearly: raw {raw_err:.3}, filtered {fir_err:.3}");
}

#[test]
fn rms_of_known_signals() {
    assert!(close(rms(&[3.0, -3.0, 3.0, -3.0]), 3.0, 1e-5), "a ±3 square wave has RMS 3");
    let sine: Vec<f32> = (0..400).map(|n| (2.0 * std::f32::consts::PI * n as f32 / 40.0).sin()).collect();
    assert!(close(rms(&sine), 0.7071, 1e-3), "a unit sine has RMS 1/√2, got {}", rms(&sine));
    assert_eq!(rms(&[]), 0.0, "empty slice → 0.0, not NaN");
}

#[test]
fn convolution_identity_and_flat_images() {
    let img = test_image();
    assert_eq!(convolve3x3(&img, 32, 32, IDENTITY, 1), img, "the identity kernel must return the image unchanged");
    assert_eq!(convolve3x3(&img, 32, 32, IDENTITY, 0), img, "divisor 0 is treated as 1");
    let flat = vec![100u8; 7 * 5];
    assert_eq!(
        convolve3x3(&flat, 7, 5, BOX, 9),
        flat,
        "blurring a flat image must keep it flat — dark edges mean the border isn't replicated"
    );
}

#[test]
fn box_blur_spreads_an_impulse() {
    let mut img = vec![0u8; 5 * 5];
    img[2 * 5 + 2] = 255;
    let out = convolve3x3(&img, 5, 5, BOX, 9);
    for y in 0..5 {
        for x in 0..5 {
            let want = if (1..=3).contains(&x) && (1..=3).contains(&y) { 28 } else { 0 };
            assert_eq!(out[y * 5 + x], want, "pixel ({x},{y}): 255 / 9 = 28 inside the 3×3 neighbourhood, 0 outside");
        }
    }
}

#[test]
fn sharpen_clamps_to_pixel_range() {
    // left half 50, right half 200: sharpening overshoots on both sides of the edge
    let img: Vec<u8> = (0..4 * 6).map(|i| if i % 6 < 3 { 50 } else { 200 }).collect();
    let out = convolve3x3(&img, 6, 4, SHARPEN, 1);
    assert_eq!(out[1 * 6 + 2], 0, "dark side of the edge: 250 - 350 = -100 must clamp to 0");
    assert_eq!(out[1 * 6 + 3], 255, "bright side of the edge: 1000 - 650 = 350 must clamp to 255");
    assert_eq!(out[1 * 6 + 0], 50, "far from the edge nothing changes");
}

#[test]
fn sobel_finds_edges() {
    // vertical step edge between x = 3 and x = 4
    let step: Vec<u8> = (0..8 * 8).map(|i| if i % 8 < 4 { 0 } else { 255 }).collect();
    let edges = sobel_magnitude(&step, 8, 8);
    assert_eq!(edges[3 * 8 + 3], 255, "next to the edge |gx| = 4 × 255, clamped to 255");
    assert_eq!(edges[3 * 8 + 4], 255);
    assert_eq!(edges[3 * 8 + 0], 0, "flat regions have no gradient");
    assert_eq!(edges[0 * 8 + 6], 0, "the replicate border must not invent edges at the image boundary");

    let img = test_image();
    let blurred = convolve3x3(&img, 32, 32, BOX, 9);
    let sobel = sobel_magnitude(&blurred, 32, 32);
    viz(
        "2_images",
        format!(
            r#"{{"kind":"images","title":"Your convolve3x3() and sobel_magnitude()","images":[{{"label":"input (noisy)","width":32,"height":32,"pixels":[{}]}},{{"label":"box blur 3×3","width":32,"height":32,"pixels":[{}]}},{{"label":"Sobel of blurred","width":32,"height":32,"pixels":[{}]}}]}}"#,
            join_u8(&img),
            join_u8(&blurred),
            join_u8(&sobel)
        ),
    );
    assert!(sobel[15 * 32 + 6] > 150, "the disk's left rim (x≈6, y=15) should be a strong edge, got {}", sobel[15 * 32 + 6]);
    assert!(sobel[15 * 32 + 16] < 100, "the disk's centre should be nearly edge-free, got {}", sobel[15 * 32 + 16]);
}

#[test]
fn sine_source_is_an_infinite_iterator() {
    let first: Vec<f32> = SineSource::new(50.0, 200.0, 2.0).take(5).collect();
    let want = [0.0, 2.0, 0.0, -2.0, 0.0];
    for (i, (g, w)) in first.iter().zip(want).enumerate() {
        assert!(close(*g, w, 1e-4), "50 Hz at 200 Hz, amplitude 2: sample {i} should be {w}, got {first:?}");
    }
    assert!(SineSource::new(1.0, 100.0, 1.0).nth(10_000).is_some(), "an infinite source never returns None");
    // every adapter works on your type
    let power = SineSource::new(10.0, 1000.0, 3.0).take(1000).map(|x| x * x).sum::<f32>() / 1000.0;
    assert!(close(power, 4.5, 0.01), "mean power of amplitude 3 is 3²/2 = 4.5, got {power}");
}

#[test]
fn ramp_yields_values_up_to_stop() {
    assert_eq!(Ramp::new(0, 1000, 250).collect::<Vec<_>>(), vec![0, 250, 500, 750, 1000], "stop is inclusive");
    assert_eq!(Ramp::new(5, 5, 1).collect::<Vec<_>>(), vec![5]);
    assert_eq!(Ramp::new(0, 4095, 1).count(), 4096, "a full 12-bit DAC sweep has 4096 codes");
    assert_eq!(
        Ramp::new(65_530, u16::MAX, 4).collect::<Vec<_>>(),
        vec![65_530, 65_534],
        "65534 + 4 overflows u16 — the ramp must stop instead of panicking or wrapping"
    );
    assert_eq!(Ramp::new(0, 100, 0).next(), None, "step 0 would never finish → yields nothing");
    assert_eq!(Ramp::new(10, 5, 1).next(), None, "start > stop → yields nothing");
}
