// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to make the camera image dimmer or flatter: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let brightness = boti::slider("brightness (mean gray level)", 110.0, 30.0, 220.0);
    let contrast = boti::slider("contrast (± gray levels)", 20.0, 2.0, 100.0);
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // The task's example: four pixels
    let tiny = [10u8, 10, 20, 30];

    // 1: count each gray level (a HashMap has no order, so sort a copy before printing)
    let hist = histogram(&tiny);
    let mut sorted: Vec<(u8, u32)> = hist.iter().map(|(&v, &c)| (v, c)).collect();
    sorted.sort();
    println!("1. histogram([10, 10, 20, 30]) → {sorted:?}  (gray level, count)  {}", mark(sorted == [(10, 2), (20, 1), (30, 1)], "[(10, 2), (20, 1), (30, 1)]"));

    // 2: the most common gray level
    let top = most_frequent(&hist);
    println!("2. most_frequent → {top:?}  {}", mark(top == Some(10), "Some(10)"));

    // 3: the same counts in a plain array
    let dense = dense_histogram(&tiny);
    println!("3. dense_histogram → [10] = {}, [20] = {}, [15] = {}  {}", dense[10], dense[20], dense[15], mark(dense[10] == 2 && dense[20] == 1 && dense[15] == 0, "2, 1, 0"));

    // 4: the lookup table that spreads the gray levels over 0..=255
    let lut = equalization_lut(&hist);
    println!("4. equalization_lut → 10 ↦ {}, 20 ↦ {}, 30 ↦ {}  {}", lut[10], lut[20], lut[30], mark((lut[10], lut[20], lut[30]) == (0, 128, 255), "0, 128, 255"));

    // 5: apply it to every pixel
    let out = apply_lut(&tiny, &lut);
    println!("5. apply_lut → {out:?}  {}", mark(out == [0, 0, 128, 255], "[0, 0, 128, 255]"));

    // Now a real (made-up) 96×96 camera frame: a dim, washed-out scene with a sun and a horizon
    let (w, h) = (96usize, 96usize);
    let mut frame = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f64 / w as f64, y as f64 / h as f64);
            let sky = if fy < 0.6 { 0.3 + 0.4 * fy } else { -0.6 + 0.3 * (fx * 12.0).sin() * fy };
            let sun = (-((fx - 0.7).powi(2) + (fy - 0.25).powi(2)) * 60.0).exp();
            let shade = (sky + sun).clamp(-1.0, 1.0); // -1 … 1
            frame.push((brightness + contrast * shade).round().clamp(0.0, 255.0) as u8);
        }
    }
    let lut = equalization_lut(&histogram(&frame));
    let equalized = apply_lut(&frame, &lut);
    let used = |img: &[u8]| dense_histogram(img).iter().filter(|&&c| c > 0).count();
    let span = |img: &[u8]| (img.iter().min().copied().unwrap_or(0), img.iter().max().copied().unwrap_or(0));
    println!("   96×96 camera frame: gray {:?} (min, max) → after equalization {:?}, still {} distinct levels", span(&frame), span(&equalized), used(&equalized));

    boti::images("Histogram equalization").image("camera frame", w, h, &frame).image("after apply_lut", w, h, &equalized).show();
    boti::chart("How many pixels have each gray level (dense_histogram)")
        .x_label("gray level (0 = black, 255 = white)")
        .y_label("pixels")
        .x_range(0.0, 255.0)
        .line("before", &dense_histogram(&frame))
        .line("after equalization", &dense_histogram(&equalized))
        .show();
    boti::chart("Your equalization_lut: input gray → output gray")
        .x_label("input gray level")
        .y_label("output gray level")
        .x_range(0.0, 255.0)
        .steps("lut", &lut)
        .show();
}
