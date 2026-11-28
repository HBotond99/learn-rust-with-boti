// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to change the calibration: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: String| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // A short buffer of raw ADC samples. 1 and 2 only borrow it (&samples) to read it.
    let mut samples: Vec<i16> = vec![512, 530, 498, 610, 575, 505, 520, 540];
    println!("   samples = {samples:?}");
    let mm = min_max(&samples);
    println!("1. min_max(&samples) → smallest {}, largest {}  {}", mm.0, mm.1, mark(mm == (498, 610), "(498, 610)".into()));
    let m = mean(&samples);
    println!("2. mean(&samples) → {m:.2}  {}", mark((m - 536.25).abs() < 1e-3, "536.25".into()));
    let big = mean(&vec![30_000; 1000]);
    println!("   mean of 1000 × 30000 → {big:.1}  (the sum is 30 million: too big for i16)  {}", mark((big - 30_000.0).abs() < 1e-3, "30000.0".into()));

    // 3 and 4 borrow it mutably (&mut samples) and change it in place
    calibrate(&mut samples, 500, 2.0);
    println!("3. calibrate(−500, ×2.0) → {samples:?}  {}", mark(samples == [24, 60, -4, 220, 150, 10, 40, 80], "[24, 60, -4, 220, 150, 10, 40, 80]".into()));
    remove_baseline(&mut samples);
    println!("4. remove_baseline → {samples:?}  (mean 72.5 rounds to 73)  {}", mark(samples == [-49, -13, -77, 147, 77, -63, -33, 7], "[-49, -13, -77, 147, 77, -63, -33, 7]".into()));

    // 5: ping-pong DMA buffers: swap the two Vecs, no copying
    let (mut ready, mut filling): (Vec<i16>, Vec<i16>) = (vec![1, 2, 3], vec![10, 20, 30, 40]);
    swap_buffers(&mut ready, &mut filling);
    println!("5. swap_buffers → ready = {ready:?}, filling = {filling:?}  {}", mark(ready == [10, 20, 30, 40] && filling.is_empty(), "ready = [10, 20, 30, 40], filling = []".into()));

    // A whole buffer from a load cell: a sensor offset of ~1200 counts, a slow wave and some noise
    let offset = boti::slider("calibrate: offset (counts)", 1200.0, 0.0, 2000.0) as i16;
    let gain = boti::slider("calibrate: gain", 4.0, 0.0, 100.0) as f32;
    let raw: Vec<i16> = (0..200).map(|i| {
        let t = i as f32;
        (1200.0 + 300.0 * (t / 20.0).sin() + 25.0 * (t * 7.31).sin() * (t * 3.17).cos()) as i16
    }).collect();
    let mut cal = raw.clone();
    calibrate(&mut cal, offset, gain);
    let mut centred = cal.clone();
    remove_baseline(&mut centred);
    let (lo, hi) = min_max(&cal);
    println!("   load cell: calibrate(−{offset}, ×{gain:.1}) → range {lo} … {hi}, mean {:.0}; after remove_baseline mean {:.1}", mean(&cal), mean(&centred));
    if hi == i16::MAX || lo == i16::MIN { println!("   the gain is so high that samples hit the i16 limit and saturate (flat tops)"); }

    boti::chart("Raw ADC samples (borrowed with &)").x_label("sample").y_label("counts").x_range(0.0, 199.0)
        .line("raw", &raw).hline(offset, "offset slider").show();
    boti::chart("After your calibrate and remove_baseline (&mut)").x_label("sample").y_label("calibrated units").x_range(0.0, 199.0)
        .line("calibrate", &cal).line("remove_baseline", &centred).hline(0, "zero").show();
}
