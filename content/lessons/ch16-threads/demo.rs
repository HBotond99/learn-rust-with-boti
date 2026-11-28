// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to change the block size and the number of threads: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let ok = |good: bool, expected: &str| if good { "✓".to_string() } else { format!("✗ expected {expected}") };
    let block_size = boti::slider("block size (samples)", 50.0, 5.0, 200.0) as usize;
    let threads = boti::slider("threads for parallel_rows", 4.0, 1.0, 8.0) as usize;

    // 1 · statistics for a single block of vibration samples
    let s = block_stats(0, &[0.5, -1.0, 0.25, 0.75]);
    println!("1. block_stats([0.5, −1, 0.25, 0.75]) → rms {:.4}, peak {}  {}", s.rms, s.peak, ok((s.rms - 0.6847).abs() < 1e-3 && s.peak == 1.0, "rms 0.6847, peak 1"));
    let e = block_stats(1, &[]);
    println!("   empty block → rms {}, peak {}  {}", e.rms, e.peak, ok(e.rms == 0.0 && e.peak == 0.0, "0 and 0"));

    // 2 · a 1-second vibration recording (1 kHz) through the two-thread pipeline: a machine that starts shaking at 400 ms
    let samples: Vec<f32> = (0..1000).map(|n| {
        let t = n as f32 / 1000.0;
        let shake = if n >= 400 { 1.0 - (-(t - 0.4) * 8.0).exp() } else { 0.0 }; // the vibration builds up
        0.1 * (t * 377.0).sin() + shake * (t * 1131.0).sin() + 0.05 * (n as f32 * 12.9898).sin()
    }).collect();
    let small = run_pipeline(vec![0.1, -0.2, 0.3, -0.1, 1.0, -0.9, 0.8, -1.2, 0.05, -0.05], 4);
    let idx: Vec<usize> = small.iter().map(|b| b.index).collect();
    println!("2. run_pipeline(10 samples, blocks of 4) → block indices {idx:?}  {}", ok(idx == [0, 1, 2], "[0, 1, 2] (sorted)"));
    println!("   run_pipeline(…, 0) → {:?}  {}", run_pipeline(vec![1.0], 0), ok(run_pipeline(vec![1.0], 0).is_empty(), "[]"));
    let blocks = run_pipeline(samples.clone(), block_size);
    println!("   1000 samples in blocks of {block_size} → {} results (the last block may be shorter)", blocks.len());
    let rms: Vec<f32> = blocks.iter().map(|b| b.rms).collect();
    let peak: Vec<f32> = blocks.iter().map(|b| b.peak).collect();
    boti::chart("Vibration signal (acquisition thread input)").x_label("time (ms)").y_label("g").x_range(0.0, 999.0)
        .line("samples", &samples).show();
    boti::chart(&format!("Per-block results from the processing thread ({block_size} samples per block)"))
        .x_label("block index").y_label("g").x_range(0.0, (blocks.len().max(1) - 1) as f64)
        .steps("peak", &peak).steps("rms", &rms).hline(0.5, "alarm level").show();

    // 3 · three sensor threads sharing one channel; the result is sorted by (seq, sensor)
    let readings = merge_sensors(vec![vec![100, 101, 102], vec![200, 201], vec![300]]);
    let values: Vec<u16> = readings.iter().map(|r| r.value).collect();
    println!("3. merge_sensors → values in (seq, sensor) order {values:?}  {}", ok(values == [100, 200, 300, 101, 201, 102], "[100, 200, 300, 101, 201, 102]"));

    // 4 · a 64×64 image processed in horizontal strips on scoped threads; each strip gets its thread's shade
    let n = parallel_rows(&mut vec![10u8; 4 * 6], 4, 3, |_, _| {});
    println!("4. parallel_rows(4×6 image, 3 threads) → {n} strips  {}", ok(n == 3, "3"));
    let (w, h) = (64usize, 64usize);
    let mut image = vec![0u8; w * h];
    let seen = std::sync::Mutex::new(Vec::new()); // which threads have shown up, in order
    let strips = parallel_rows(&mut image, w, threads, |y, row| {
        let me = std::thread::current().id();
        let k = { let mut s = seen.lock().unwrap(); if !s.contains(&me) { s.push(me); } s.iter().position(|t| *t == me).unwrap() };
        for (x, px) in row.iter_mut().enumerate() {
            *px = (60 + k * 20).min(200) as u8 + if (x / 8 + y / 8) % 2 == 0 { 0 } else { 40 }; // thread shade + checkerboard
        }
    });
    println!("   64 rows on {threads} threads → {strips} strips, run by {} different threads", seen.lock().unwrap().len());
    boti::images("parallel_rows: one shade per thread").image(&format!("{strips} strips"), w, h, &image).show();
}
