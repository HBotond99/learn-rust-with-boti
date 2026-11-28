// ▶ Run (F5) starts here. This example main() calls your functions, then runs a simulated motor with them.
// Move the sliders under the Run output to change the PWM frequency, the filter or the controller: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: the potentiometer's calibration table: (raw ADC count, millivolts)
    let table = [(0u16, 100u32), (1000, 900), (3000, 2600), (4095, 3100)];
    for (raw, want) in [(0u16, 100u32), (500, 500), (2048, 1790), (4095, 3100), (5000, 3100)] {
        let mv = raw_to_millivolts(raw, &table);
        println!("1. raw {raw:4} → {mv:4} mV  {}", mark(mv == want, &format!("{want} mV")));
    }
    println!("   empty table → {} mV  {}", raw_to_millivolts(1234, &[]), mark(raw_to_millivolts(1234, &[]) == 0, "0"));

    // 2: how many duty bits does the 80 MHz LEDC clock allow at a given PWM frequency?
    let fixed = ledc_max_duty_bits(20_000, 80_000_000);
    println!("2. 20 kHz on 80 MHz → {fixed:?} bits  {}", mark(fixed == Some(11), "Some(11)"));
    println!("   1 MHz on a 1 kHz clock → {:?}  {}", ledc_max_duty_bits(1_000_000, 1_000), mark(ledc_max_duty_bits(1_000_000, 1_000).is_none(), "None"));
    let freq = boti::slider("PWM frequency (Hz)", 20_000.0, 1_000.0, 200_000.0) as u32;
    let bits = ledc_max_duty_bits(freq, 80_000_000).unwrap_or(1);
    println!("   slider: {freq} Hz → {bits} bits = {} duty steps", 1u32 << bits);

    // 3: duty percent → timer counts, with the slider's resolution
    for (pct, want) in [(0.0, 0.0), (37.5, 0.375), (100.0, 1.0), (120.0, 1.0), (f32::NAN, 0.0)] {
        let counts = duty_counts(pct, bits);
        let want = (want * (1u32 << bits) as f32).round() as u32;
        println!("3. {pct:5.1} % → {counts:5} counts of {}  {}", 1u32 << bits, mark(counts == want, &want.to_string()));
    }

    // 4: the EMA filter, first with fixed numbers
    let mut ema = Ema::new(0.3);
    let smooth: Vec<f32> = [1000.0, 1200.0, 900.0, 1100.0].iter().map(|&x| ema.update(x)).collect();
    let ok = smooth.iter().zip([1000.0, 1060.0, 1012.0, 1038.4]).all(|(a, b)| (a - b).abs() < 0.01);
    println!("4. Ema(0.3) of 1000, 1200, 900, 1100 → {smooth:.1?}  {}", mark(ok, "[1000.0, 1060.0, 1012.0, 1038.4]"));

    // 5: the PI controller, first with fixed numbers: after hitting 100 % it must not wind up
    let mut pi = PiController::new(1.0, 1.0, 0.0, 100.0);
    let (a, b) = (pi.update(500.0, 0.0, 1.0), pi.update(0.0, 0.0, 1.0));
    println!("5. huge error → {a} % (clamped), then zero error → {b} %  {}", mark(a == 100.0 && b == 0.0, "100, then 0 (no wound-up integral)"));

    // Now everything together: 5 s of a motor (rpm ≈ 30 × duty %), a noisy speed sensor filtered by
    // your EMA, your PI setting the duty, and an extra load of 600 rpm from 2.5 s on.
    let alpha = boti::slider("EMA alpha", 0.3, 0.02, 1.0) as f32;
    let kp = boti::slider("kp", 0.02, 0.0, 0.1) as f32;
    let ki = boti::slider("ki", 0.3, 0.0, 1.0) as f32;
    let setpoint = 1500.0;
    let (mut ema, mut pi, mut rpm, mut seed) = (Ema::new(alpha), PiController::new(kp, ki, 0.0, 100.0), 0.0f32, 12345u32);
    let (mut raw, mut filtered, mut speed, mut duty) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for step in 0..500 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); // simple pseudo-random noise
        let measured = rpm + ((seed >> 8) as f32 / 16_777_216.0 - 0.5) * 120.0;
        let f = ema.update(measured);
        let u = pi.update(setpoint, f, 0.01);
        let load = if step >= 250 { 600.0 } else { 0.0 };
        rpm += (u * 30.0 - load - rpm) * 0.01 / 0.15; // 150 ms motor time constant
        raw.push(measured);
        filtered.push(f);
        speed.push(rpm);
        duty.push(u);
    }
    println!("   at the end: {:.0} rpm (setpoint {setpoint}), duty {:.1} % = {} counts", speed[499], duty[499], duty_counts(duty[499], bits));
    boti::chart("Speed sensor: raw vs your EMA").x_label("time (ms)").y_label("rpm").x_range(0.0, 4990.0)
        .line("measured (noisy)", &raw).line("EMA filtered", &filtered).show();
    boti::chart("Motor speed under your PI controller").x_label("time (ms)").y_label("rpm").x_range(0.0, 4990.0)
        .line("speed", &speed).hline(setpoint, "setpoint").show();
    boti::chart("PWM duty from your PI controller (load added at 2500 ms)").x_label("time (ms)").y_label("%").x_range(0.0, 4990.0)
        .line("duty", &duty).hline(100.0, "100 % limit").show();
}
