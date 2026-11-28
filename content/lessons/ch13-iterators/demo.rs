// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to change the filter length, the tone and the ramp: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let ok = |good: bool, expected: &str| if good { "✓".to_string() } else { format!("✗ expected {expected}") };
    let near = |a: &[f32], b: &[f32]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3);
    let taps_n = boti::slider("moving-average taps", 15.0, 1.0, 51.0) as usize;
    let tone_hz = boti::slider("SineSource frequency (Hz)", 5.0, 1.0, 50.0) as f32;
    let step = boti::slider("Ramp step (DAC counts)", 512.0, 5.0, 1024.0) as u16;

    // 1 · FIR: a 3-tap moving average turns 1,4,1,4,… into its averages
    let small = fir(&[1.0, 4.0, 1.0, 4.0, 1.0, 4.0], &[1.0 / 3.0; 3]);
    println!("1. fir([1,4,1,4,1,4], 3 × ⅓) → {small:.2?}  {}", ok(near(&small, &[2.0, 3.0, 2.0, 3.0]), "[2, 3, 2, 3]"));
    // a noisy 3 Hz sensor signal, 400 samples at 1 kHz, smoothed by a moving average with the slider's length
    let mut seed = 12345u32;
    let clean: Vec<f32> = (0..400).map(|n| (std::f32::consts::TAU * 3.0 * n as f32 / 1000.0).sin()).collect();
    let noisy: Vec<f32> = clean.iter().map(|c| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); // a tiny pseudo-random generator
        c + ((seed >> 8) as f32 / 16_777_216.0 - 0.5) * 0.8
    }).collect();
    let smooth = fir(&noisy, &vec![1.0 / taps_n as f32; taps_n]);
    let delay = taps_n - 1; // output i belongs to the window that ends at input i + delay
    boti::chart(&format!("fir: {taps_n}-tap moving average"))
        .x_label("time (ms)").y_label("signal").x_range(delay as f64, 399.0)
        .line("noisy input", &noisy[delay..]).line("fir output", &smooth).show();

    // 2 · RMS: how big is the noise before and after the filter?
    let noise_in: Vec<f32> = noisy.iter().zip(&clean).map(|(a, b)| a - b).collect();
    let noise_out: Vec<f32> = smooth.iter().zip(&clean[delay / 2..]).map(|(a, b)| a - b).collect(); // the average lags half a window
    println!("2. rms([1,−1,1,−1]) → {}  {}, rms([]) → {}  {}", rms(&[1.0, -1.0, 1.0, -1.0]), ok((rms(&[1.0, -1.0, 1.0, -1.0]) - 1.0).abs() < 1e-6, "1"), rms(&[]), ok(rms(&[]) == 0.0, "0"));
    println!("   noise rms: {:.3} before, {:.3} after the {taps_n}-tap filter (more taps → smoother, but the wave lags further behind)", rms(&noise_in), rms(&noise_out));

    // 3 · 2D convolution: a box blur on a 4×3 image with a vertical edge, then on a 64×64 test picture
    let edge: Vec<u8> = vec![0, 0, 200, 200, 0, 0, 200, 200, 0, 0, 200, 200];
    let blurred = convolve3x3(&edge, 4, 3, [[1; 3]; 3], 9);
    println!("3. box blur of [0 0 200 200] rows → row 0 = {:?}  {}", &blurred[..4], ok(blurred[..4] == [0, 66, 133, 200], "[0, 66, 133, 200]"));
    let (w, h) = (64usize, 64usize);
    let pic: Vec<u8> = (0..w * h).map(|i| {
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        let in_square = (8..28).contains(&x) && (10..54).contains(&y);
        let in_disc = (x - 44).pow(2) + (y - 32).pow(2) < 14 * 14;
        if in_square || in_disc { 200 } else { 40 }
    }).collect();
    let pic_blur = convolve3x3(&pic, w, h, [[1, 2, 1], [2, 4, 2], [1, 2, 1]], 16);

    // 4 · Sobel: bright where the brightness changes, black on flat areas
    let edges = sobel_magnitude(&edge, 4, 3);
    println!("4. sobel_magnitude, row 1 → {:?}  {}", &edges[4..8], ok(edges[4..8] == [0, 255, 255, 0], "[0, 255, 255, 0]"));
    let pic_edges = sobel_magnitude(&pic, w, h);
    boti::images("convolve3x3 and sobel_magnitude").image("input", w, h, &pic)
        .image("Gaussian blur (÷16)", w, h, &pic_blur).image("Sobel edges", w, h, &pic_edges).show();

    // 5 · SineSource: an endless tone generator; take() picks as many samples as we want
    let first: Vec<f32> = SineSource::new(1000.0, 8000.0, 1.0).take(3).collect();
    println!("5. SineSource(1 kHz at 8 kHz) first 3 → {first:.3?}  {}", ok(near(&first, &[0.0, 0.7071, 1.0]), "[0.000, 0.707, 1.000]"));
    let tone: Vec<f32> = SineSource::new(tone_hz, 1000.0, 2.0).take(500).collect();
    println!("   SineSource({tone_hz} Hz, amplitude 2) → rms {:.3} (a full sine: amplitude ÷ √2 ≈ 1.414)", rms(&tone));
    boti::chart(&format!("SineSource: {tone_hz} Hz at 1 kHz sampling")).x_label("time (ms)").y_label("value")
        .x_range(0.0, 499.0).line("tone", &tone).show();

    // 6 · Ramp: a DAC staircase that stops safely at the top
    let r1: Vec<u16> = Ramp::new(0, 1000, 250).collect();
    let r2: Vec<u16> = Ramp::new(65_530, u16::MAX, 4).collect();
    let r3: Vec<u16> = Ramp::new(5, 1, 1).collect();
    println!("6. Ramp(0, 1000, 250) → {r1:?}  {}", ok(r1 == [0, 250, 500, 750, 1000], "[0, 250, 500, 750, 1000]"));
    println!("   Ramp(65530, 65535, 4) → {r2:?}  {} (no overflow)", ok(r2 == [65_530, 65_534], "[65530, 65534]"));
    println!("   Ramp(5, 1, 1) → {r3:?}  {}", ok(r3.is_empty(), "[]"));
    let stairs: Vec<u16> = Ramp::new(0, 4095, step).collect();
    boti::chart(&format!("Ramp(0, 4095, {step}): {} steps for a 12-bit DAC", stairs.len()))
        .x_label("step").y_label("DAC counts").steps("DAC value", &stairs).hline(4095.0, "12-bit maximum").show();
}
