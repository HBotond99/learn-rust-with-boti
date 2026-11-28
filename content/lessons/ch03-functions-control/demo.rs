// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to try other values: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: String| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: controller outputs → PWM duty cycle 0..=100 %
    for (x, want) in [(-20, 0), (42, 42), (150, 100)] {
        let d = clamp_percent(x);
        println!("1. clamp_percent({x:>4}) → {d:>3} %  {}", mark(d == want, want.to_string()));
    }

    // 2: thermostat with setpoint 21 °C and a 1 °C band (heat below 20.5, stop above 21.5)
    for (t, on, want) in [(20.0, false, true), (22.0, true, false), (21.2, true, true), (21.2, false, false)] {
        let h = heater_command(t, 21.0, 1.0, on);
        println!("2. heater_command({t} °C, heater was {}) → {}  {}", if on { "on " } else { "off" }, if h { "heat" } else { "off " }, mark(h == want, want.to_string()));
    }
    // ... and an hour in a room that loses heat to the 10 °C outside, one step every 10 s
    let setpoint = boti::slider("setpoint (°C)", 21.0, 15.0, 25.0) as f32;
    let band = boti::slider("hysteresis band (°C)", 1.0, 0.0, 4.0) as f32;
    let (mut temp, mut heater) = (18.0_f32, false);
    let (mut temps, mut heats) = (Vec::new(), Vec::new());
    let mut switches = 0;
    for _ in 0..360 {
        let new = heater_command(temp, setpoint, band, heater);
        if new != heater { switches += 1; }
        heater = new;
        temp += 10.0 * (if heater { 0.02 } else { 0.0 } - 0.0005 * (temp - 10.0));
        temps.push(temp);
        heats.push(if heater { setpoint - band / 2.0 - 1.0 } else { setpoint - band / 2.0 - 2.0 });
    }
    println!("   one hour with band {band:.1} °C: the heater switched {switches} times (a wider band means fewer clicks)");
    boti::chart("Room temperature with your thermostat").x_label("time (min)").y_label("°C").x_range(0.0, 60.0)
        .line("room", &temps).steps("heater (up = on)", &heats)
        .hline(setpoint + band / 2.0, "switch off").hline(setpoint - band / 2.0, "switch on").show();

    // 3 and 4: a fixed test pulse first (a peak every 75 samples = 4 beats in 3 s → 80 bpm)
    let mut test = [0.2_f32; 300];
    for i in 0..300 { if i % 75 < 5 { test[i] = 0.9; } }
    let b = count_beats(test, 0.6, 0.4);
    println!("3. count_beats(test pulse) → {b} beats  {}", mark(b == 4, "4".into()));
    let bpm = heart_rate_bpm(4, 3);
    println!("4. heart_rate_bpm(4 beats, 3 s) → {bpm} bpm  {}", mark(bpm == 80, "80".into()));
    println!("   heart_rate_bpm(4 beats, 0 s) → {} bpm  {}", heart_rate_bpm(4, 0), mark(heart_rate_bpm(4, 0) == 0, "0".into()));

    // ... then a realistic finger-sensor (PPG) signal: a main peak, a smaller second bump, and noise
    let pulse = boti::slider("true pulse (bpm)", 80.0, 40.0, 180.0) as f32;
    let high = boti::slider("high threshold", 0.8, 0.3, 1.3) as f32;
    let low = boti::slider("low threshold", 0.4, 0.1, 1.0) as f32;
    let mut ppg = [0.0_f32; 300];
    for i in 0..300 {
        let phase = (i as f32 / 100.0 * pulse / 60.0).fract(); // 0..1 within one heartbeat
        let bump = |centre: f32, width: f32| (-((phase - centre) / width).powi(2)).exp();
        let noise = 0.05 * (i as f32 * 12.9898).sin() * (i as f32 * 4.1414).cos();
        ppg[i] = 0.2 + bump(0.15, 0.05) + 0.4 * bump(0.4, 0.08) + noise;
    }
    let beats = count_beats(ppg, high, low);
    println!("   PPG at {pulse:.0} bpm: count_beats → {beats} beats in 3 s → heart_rate_bpm = {} bpm", heart_rate_bpm(beats, 3));
    println!("   (3 s only holds a few beats, so the estimate jumps in steps of 20 bpm; lower 'high' to see the second bump counted twice)");
    boti::chart("Pulse signal (PPG) and your Schmitt trigger").x_label("time (s)").y_label("signal").x_range(0.0, 3.0)
        .line("PPG", &ppg).hline(high, "high: count a beat").hline(low, "low: re-arm").show();
}
