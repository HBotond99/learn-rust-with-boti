// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// (Until TODO 1 and 2 compile, Run shows the compiler's error instead: fix those first.)
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: String| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 2: the stepper stage moves 200 steps of 5 µm each, starting at 0
    let pos = integrate_steps(200, 5);
    println!("2. integrate_steps(200 steps × 5 µm) → {pos} µm = {:.1} mm  {}", pos as f32 / 1000.0, mark(pos == 1_000, "1000 µm".into()));

    // 1 and 3: the timer ticks 16 million times per second, so 16 000 ticks are one millisecond
    for (ticks, want) in [(16_000, 1), (1_000_000, 62), (160_000_000, 10_000)] {
        let ms = ticks_to_ms(ticks);
        println!("3. ticks_to_ms({ticks:>11}) → {ms:>5} ms  {}", mark(ms == want, format!("{want} ms")));
    }
    println!("   (1 000 000 ticks are 62.5 ms; integer division rounds down to 62)");

    // 4: raw sensor value = hundredths of a °C + 500 offset → whole °C
    for (raw, want) in [(2650, 21), (3700, 32), (500, 0)] {
        let c = sensor_to_celsius(raw);
        println!("4. sensor_to_celsius({raw}) → {c} °C   ({raw} − 500 = {}, ÷ 100)  {}", raw - 500, mark(c == want, format!("{want} °C")));
    }
}
