// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to change the filter window: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: a 3-sample box-car on six samples → 6 − 3 + 1 = 4 outputs
    let avg = moving_average(&[1.0, 2.0, 6.0, 2.0, 1.0, 3.0], 3);
    let want = [3.0, 10.0 / 3.0, 3.0, 2.0];
    let ok = avg.len() == 4 && avg.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4);
    println!("1. moving_average([1, 2, 6, 2, 1, 3], window 3) → {avg:.2?}  {}", mark(ok, "[3.00, 3.33, 3.00, 2.00]"));

    // ... and on a noisy sensor trace: 3 s at 100 Hz, a slow wave plus random noise
    let window = boti::slider("moving_average window (samples)", 9.0, 1.0, 60.0) as usize;
    let noise = boti::slider("noise level", 0.4, 0.0, 1.0) as f32;
    let mut seed: u32 = 12345;
    let trace: Vec<f32> = (0..300).map(|i| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345); // simple pseudo-random numbers
        let r = (seed >> 16) as f32 / 65_535.0 - 0.5;
        (i as f32 * std::f32::consts::TAU / 150.0).sin() + noise * 2.0 * r
    }).collect();
    let smooth = moving_average(&trace, window);
    // output k is the mean of trace[k..k + window], so it belongs to the middle of that window: shift it there
    let mut aligned = vec![f32::NAN; (window - 1) / 2];
    aligned.extend(&smooth);
    println!("   noisy trace: {} samples in, {} out with window {window} (bigger window = smoother but slower to follow)", trace.len(), smooth.len());
    boti::chart("Your moving_average on a noisy signal").x_label("time (s)").y_label("signal").x_range(0.0, 3.0)
        .line("noisy input", &trace).line(&format!("moving_average, window {window}"), &aligned).show();

    // 2: cut out the first heartbeat around its R-peak (a slice of ecg, no copy)
    let ecg: [i16; 12] = [0, 2, 1, 3, 40, 180, 420, 300, 60, 5, 2, 0];
    let beat = beat_window(&ecg, 100, 2);
    println!("2. beat_window(ecg, threshold 100, ±2) → {beat:?}  (above 100 at 180, climbs to the peak 420)  {}", mark(beat == [40, 180, 420, 300, 60], "[40, 180, 420, 300, 60]"));
    println!("   beat_window(ecg, threshold 500, ±2) → {:?}  (no beat)  {}", beat_window(&ecg, 500, 2), mark(beat_window(&ecg, 500, 2).is_empty(), "[]"));

    // 3: a 2-byte header, then the payload
    let frame: [u8; 6] = [0xAA, 0x04, 1, 2, 3, 4];
    let (header, payload) = split_header(&frame, 2);
    println!("3. split_header(frame, 2) → header {header:02X?}, payload {payload:?}  {}", mark(header == [0xAA, 0x04] && payload == [1, 2, 3, 4], "[AA, 04] and [1, 2, 3, 4]"));
    let (header, payload) = split_header(&frame[..1], 2);
    println!("   split_header(1-byte frame, 2) → header {header:02X?}, payload {payload:?}  {}", mark(header == [0xAA] && payload.is_empty(), "[AA] and []"));

    // 4: the command word of serial lines
    for (line, want) in [("  SET kp=1.20\r\n", "SET"), ("STOP\r\n", "STOP"), ("   ", "")] {
        let name = command_name(line);
        println!("4. command_name({line:?}) → {name:?}  {}", mark(name == want, &format!("{want:?}")));
    }

    // 5: remove the DC from the middle three samples only (mean of 2, 4, 6 is 4)
    let mut buffer = [5.0_f32, 2.0, 4.0, 6.0, 5.0];
    remove_dc(&mut buffer[1..4]);
    println!("5. remove_dc(&mut buffer[1..4]) → {buffer:?}  (the 5s outside the slice are untouched)  {}", mark(buffer == [5.0, -2.0, 0.0, 2.0, 5.0], "[5.0, -2.0, 0.0, 2.0, 5.0]"));
}
