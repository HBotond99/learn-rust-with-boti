// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to retune both filters: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let size = boti::slider("moving average: window size (samples)", 8.0, 1.0, 40.0) as usize;
    let alpha = boti::slider("exp filter: alpha", 0.15, 0.01, 1.0);
    let noise = boti::slider("sensor noise (± kPa)", 4.0, 0.0, 20.0);
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: one generic function, three sample types
    let (a, b) = (largest(&[3, -7, 12, 5]), largest(&[3.30_f32, 3.28, 3.31]));
    let empty: [u8; 0] = [];
    println!("1. largest: i32 [3, -7, 12, 5] → {a:?}, f32 volts → {b:?}, empty u8 → {:?}  {}", largest(&empty), mark(a == Some(12) && b == Some(3.31) && largest(&empty).is_none(), "Some(12), Some(3.31), None"));

    // 2: a moving average over i32 counts, window of 2
    let mut counts = MovingAverage::new(2);
    let got = [counts.push(4), counts.push(6), counts.push(10)];
    println!("2. MovingAverage(2): push 4, 6, 10 → {got:?}  {}", mark(got == [4.0, 5.0, 8.0], "[4.0, 5.0, 8.0] (no zero padding at the start)"));

    // 3: the exponential filter takes any number type, one call at a time
    let mut exp = ExpFilter::new(0.5);
    let before = exp.value();
    let got = [exp.update(10.0_f32), exp.update(20_i32), exp.update(20_u8)];
    println!("3. ExpFilter(0.5): value() first → {before:?}; update 10, 20, 20 → {got:?}  {}", mark(before.is_none() && got == [10.0, 15.0, 17.5], "None; [10.0, 15.0, 17.5]"));

    // A pressure sensor at 100 samples/s: 100 kPa, jumps to 150 kPa at 1 s, plus noise (simple pseudo-random, no crates)
    let mut seed: u32 = 7;
    let mut rand = move || {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) as f32 / 32768.0 - 1.0 // -1 … 1
    };
    let raw: Vec<f32> = (0..300).map(|i| if i < 100 { 100.0 } else { 150.0 } + noise as f32 * rand()).collect();
    let mut avg = MovingAverage::new(size);
    let mut low_pass = ExpFilter::new(alpha);
    let avg_out: Vec<f64> = raw.iter().map(|&p| avg.push(p)).collect();
    let exp_out: Vec<f64> = raw.iter().map(|&p| low_pass.update(p)).collect();
    // how long until each filter shows 90 % of the jump (> 145 kPa)?
    let rise = |v: &[f64]| v[100..].iter().position(|&p| p > 145.0).map_or("never".to_string(), |n| format!("{} ms", n * 10));
    println!("   pressure step 100 → 150 kPa: moving average reaches 145 kPa after {}, exp filter after {}", rise(&avg_out), rise(&exp_out));

    boti::chart("Noisy pressure step through your two filters")
        .x_label("time (ms)")
        .y_label("kPa")
        .x_range(0.0, 2990.0)
        .line("sensor", &raw)
        .line(&format!("MovingAverage({size})"), &avg_out)
        .line(&format!("ExpFilter(alpha {alpha:.2})"), &exp_out)
        .show();

    // 4: timestamped battery readings
    let first = Reading::new(3.70_f32, 1_000);
    let later = Reading::new(3.65_f32, 11_000);
    let rate = first.rate_per_s(&later);
    println!("4. 3.70 V at 1 s → 3.65 V at 11 s: rate_per_s → {rate:.4} V/s  {}", mark((rate + 0.005).abs() < 1e-6, "-0.0050 V/s"));
    let back = later.rate_per_s(&first);
    println!("   backwards in time: rate_per_s → {back}  {}", mark(back == 0.0, "0"));
    let mv = later.to_millivolts();
    println!("   to_millivolts → {mv:?}  {}", mark(mv == Reading { value: 3650, timestamp_ms: 11_000 }, "Reading { value: 3650, timestamp_ms: 11000 }"));
    println!("   Reading::new([0x12, 0x34], 500) → {:?}  (new() works for any T, even arrays)", Reading::new([0x12_u8, 0x34], 500));
}
