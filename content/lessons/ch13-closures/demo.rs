// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to change the deadband and the gain: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let ok = |got: f32, want: f32| if (got - want).abs() < 1e-3 { "✓".to_string() } else { format!("✗ expected {want}") };
    let half_width = boti::slider("deadband half-width (°C)", 0.5, 0.0, 3.0) as f32;
    let gain = boti::slider("controller gain (% per °C)", 10.0, 0.0, 30.0) as f32;

    // 1 · a linear block: y = 2x + 1
    let scale = make_linear(2.0, 1.0);
    println!("1. make_linear(2, 1) at 3.0 → {}  {}", scale(3.0), ok(scale(3.0), 7.0));

    // 2 · a deadband ignores small controller errors (here ±0.5 °C)
    let db = make_deadband(0.5);
    println!("2. make_deadband(0.5): at 0.3 → {}  {}, at 1.5 → {}  {}, at −2.0 → {}  {}",
        db(0.3), ok(db(0.3), 0.0), db(1.5), ok(db(1.5), 1.0), db(-2.0), ok(db(-2.0), -1.5));

    // 3 · chain them: the deadband runs first, then the gain → a heater controller
    let controller = compose(make_deadband(half_width), make_linear(gain, 0.0));
    let c = compose(make_linear(2.0, 0.0), make_linear(1.0, 1.0)); // (x·2) then +1: order matters!
    println!("3. compose(×2, +1) at 3.0 → {}  {}  (f runs first: 3·2 + 1)", c(3.0), ok(c(3.0), 7.0));
    println!("   controller (sliders) at an error of 2 °C → heater {:.1} %", controller(2.0));

    // its transfer curve: temperature error −5…5 °C in → heater power out
    let errors: Vec<f32> = (0..=200).map(|i| -5.0 + i as f32 * 0.05).collect();
    let deadband_out = apply_all(&errors, make_deadband(half_width));
    let controller_out = apply_all(&errors, &controller);
    boti::chart("Transfer curves: error in → output")
        .x_label("temperature error (°C)").y_label("output").x_range(-5.0, 5.0)
        .line("make_deadband (°C)", &deadband_out).line("compose → controller (%)", &controller_out)
        .show();

    // 4 · the thermistor calibration curve, measured at three points: volts → °C
    let curve = make_lookup(vec![(0.5, -10.0), (1.5, 25.0), (2.5, 60.0)]);
    println!("4. make_lookup: 0.2 V → {} °C  {} (clamped), 1.0 V → {} °C  {}, 3.0 V → {} °C  {} (clamped)",
        curve(0.2), ok(curve(0.2), -10.0), curve(1.0), ok(curve(1.0), 7.5), curve(3.0), ok(curve(3.0), 60.0));
    let volts: Vec<f32> = (0..=300).map(|i| i as f32 * 0.01).collect();

    // 5 · apply the curve to every voltage, counting the calls in a captured variable (FnMut)
    let mut calls = 0;
    let temps = apply_all(&volts, |v| {
        calls += 1;
        curve(v)
    });
    println!("5. apply_all over {} voltages → {} results, the closure counted {calls} calls  {}",
        volts.len(), temps.len(), if calls == 301 && temps.len() == 301 { "✓" } else { "✗ expected 301" });
    boti::chart("Calibration curve (make_lookup + apply_all)")
        .x_label("thermistor voltage (V)").y_label("°C").x_range(0.0, 3.0)
        .line("temperature", &temps).hline(25.0, "room temperature")
        .show();

    // 6 · frame numbers, including the wrap-around at u32::MAX, and an independent second counter
    let mut frames = make_frame_counter(u32::MAX - 1);
    let mut other = make_frame_counter(100);
    let (a, b, c) = (frames(), frames(), frames());
    let (d, e) = (other(), other());
    let good = (a, b, c, d, e) == (u32::MAX - 1, u32::MAX, 0, 100, 101);
    println!("6. make_frame_counter: {a}, {b}, {c} (wraps to 0) and the other one {d}, {e}  {}",
        if good { "✓" } else { "✗ expected 4294967294, 4294967295, 0 and 100, 101" });
}
