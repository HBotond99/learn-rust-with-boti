// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to play the nurse typing in a dose: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let weight = boti::slider("patient weight (kg)", 70.0, -20.0, 350.0) as f32;
    let mg_per_kg = boti::slider("dose (mg per kg)", 1.5, -1.0, 6.0) as f32;
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };
    let close = |a: f32, b: f32| (a - b).abs() < 0.01;

    // 1: a thermistor calibration: 0.0806 °C per ADC count, −50 °C offset (valid, so no panic)
    let cal = Calibration::new(0.0806, -50.0);
    println!("1. Calibration::new(0.0806, -50.0) → {cal:?}  (no panic: the gain is valid)");

    // 2: convert raw ADC counts to °C
    let (t1, t2) = (cal.apply(900), cal.apply(1000));
    println!("2. apply(900) → {t1:.2} °C, apply(1000) → {t2:.2} °C  {}", mark(close(t1, 22.54) && close(t2, 30.6), "22.54 °C, 30.60 °C"));

    // 3: a median filter ignores the one spike (4095)
    let m = median(&mut [900, 905, 4095, 898, 902]);
    println!("3. median([900, 905, 4095, 898, 902]) → {m}  {}", mark(m == 902, "902 (the middle one after sorting)"));
    let m = median(&mut [900, 910, 905, 899]);
    println!("   median([900, 910, 905, 899])       → {m}  {}", mark(m == 902, "902 (average of 900 and 905, rounded down)"));

    // 4: 80 MHz clock divided by 8000
    let hz = sample_rate_hz(80_000_000, 8000);
    println!("4. sample_rate_hz(80 MHz, ÷8000) → {hz} Hz  {}", mark(hz == 10_000, "10000 Hz"));

    // 5: nurse input: wrong values are expected here, so None instead of a crash
    let cases = [
        (70.0, 1.5, Some(105.0), "105 mg"),
        (70.0, 5.0, None, "None: 350 mg is above the 200 mg maximum"),
        (-3.0, 1.5, None, "None: negative weight"),
        (f32::NAN, 1.5, None, "None: weight is NaN"),
        (70.0, f32::INFINITY, None, "None: infinite dose rate"),
    ];
    for (i, (w, r, want, why)) in cases.into_iter().enumerate() {
        let got = checked_dose(w, r, 200.0);
        let ok = match (got, want) { (Some(a), Some(b)) => close(a, b), (None, None) => true, _ => false };
        println!("{}checked_dose({w} kg, {r} mg/kg, max 200 mg) → {got:?}  {}", if i == 0 { "5. " } else { "   " }, mark(ok, why));
    }
    match checked_dose(weight, mg_per_kg, 200.0) {
        Some(mg) => println!("   sliders: {weight:.0} kg × {mg_per_kg:.2} mg/kg → give {mg:.0} mg"),
        None => println!("   sliders: {weight:.0} kg × {mg_per_kg:.2} mg/kg → None: refused, ask the nurse to check the input"),
    }

    // Programmer bugs DO panic. Uncomment one line to see your message (the program stops there):
    // Calibration::new(0.0, 1.0);
    // median(&mut []);
    // sample_rate_hz(80_000_000, 0);
}
