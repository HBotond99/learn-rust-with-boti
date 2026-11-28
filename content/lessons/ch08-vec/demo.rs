// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to change the noise or the decimation factor: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let noise = boti::slider("ADC noise (± counts)", 150.0, 0.0, 600.0);
    let factor = boti::slider("decimation factor", 8.0, 1.0, 25.0) as usize;
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: an empty 4-slot buffer of 12-bit ADC readings
    let mut ring: RingBuffer<4> = RingBuffer::new();
    let state = (ring.len(), ring.is_empty(), ring.is_full(), ring.capacity());
    println!("1. new → len {}, is_empty {}, is_full {}, capacity {}  {}", state.0, state.1, state.2, state.3, mark(state == (0, true, false, 4), "len 0, is_empty true, is_full false, capacity 4"));

    // 2: four pushes fill it; the fifth overwrites the oldest (2010) and hands it back
    let first_four: Vec<Option<u16>> = [2010, 2034, 2051, 2047].iter().map(|&s| ring.push(s)).collect();
    println!("2. push 2010, 2034, 2051, 2047 → {first_four:?}, is_full {}  {}", ring.is_full(), mark(first_four == [None; 4] && ring.is_full(), "four None, is_full true"));
    let dropped = ring.push(2102);
    println!("   push 2102 into the full buffer → {dropped:?}  {}", mark(dropped == Some(2010), "Some(2010), the oldest sample"));

    // 3: take the oldest out again
    let oldest = ring.pop_oldest();
    println!("3. pop_oldest → {oldest:?}, len now {}  {}", ring.len(), mark(oldest == Some(2034) && ring.len() == 3, "Some(2034), len 3"));

    // 4: what's left, oldest first
    let left = ring.to_vec();
    println!("4. to_vec → {left:?}  {}", mark(left == [2051, 2047, 2102], "[2051, 2047, 2102]"));

    // 5: their average
    let mean = ring.mean();
    let ok = mean.is_some_and(|m| (m - 2066.67).abs() < 0.01) && RingBuffer::<4>::new().mean().is_none();
    println!("5. mean → {mean:?}, empty buffer → {:?}  {}", RingBuffer::<4>::new().mean(), mark(ok, "Some(2066.67), None"));

    // 6: average groups of samples into one
    let d = decimate(&[10, 20, 30, 40, 50], 2);
    println!("6. decimate([10, 20, 30, 40, 50], 2) → {d:?}  {}", mark(d == [15, 35], "[15, 35] (the lone 50 is dropped)"));
    println!("   decimate(.., 0) → {:?}  {}", decimate(&[10, 20], 0), mark(decimate(&[10, 20], 0).is_empty(), "[]"));

    // A noisy 3 Hz signal sampled at 1 kHz for 0.5 s (simple pseudo-random noise, no crates)
    let mut seed: u32 = 12345;
    let mut rand = move || {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) as f64 / 32768.0 - 1.0 // -1 … 1
    };
    let raw: Vec<u16> = (0..500)
        .map(|i| (2048.0 + 900.0 * (i as f64 * 0.003 * std::f64::consts::TAU).sin() + noise * rand()).clamp(0.0, 4095.0) as u16)
        .collect();

    // a RingBuffer<16> as a moving-average filter: push every sample, read the mean of the last 16
    let mut window: RingBuffer<16> = RingBuffer::new();
    let smooth: Vec<f32> = raw.iter().map(|&s| { window.push(s); window.mean().unwrap_or(0.0) }).collect();

    // decimate: 1 value per group, drawn as a step across its group so it lines up with the raw samples
    let slow = decimate(&raw, factor);
    let mut slow_steps: Vec<u16> = slow.iter().flat_map(|&v| std::iter::repeat(v).take(factor)).collect();
    slow_steps.resize(raw.len(), *slow.last().unwrap_or(&0)); // the dropped tail: hold the last value
    println!("   500 samples at 1 kHz → decimate(.., {factor}) → {} samples at {:.0} Hz", slow.len(), 1000.0 / factor as f64);

    boti::chart("ADC samples: raw, ring-buffer mean, decimated")
        .x_label("time (ms)")
        .y_label("ADC counts (0..4095)")
        .x_range(0.0, 499.0)
        .line("raw", &raw)
        .line("RingBuffer<16>::mean", &smooth)
        .steps("decimate", &slow_steps)
        .show();
}
