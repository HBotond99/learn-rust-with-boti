// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the slider under the Run output to change the load resistor: at 0 Ω you'll see halt() stop the program.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    // ✓ when the answer matches the task, otherwise what it should have been
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };
    let close = |a: f32, b: f32| (a - b).abs() < 1e-3 * b.abs().max(1.0);

    // 1: unit-safe arithmetic. An LED (2.0 V drop) and a 220 Ω resistor on a 3.3 V rail.
    let rail = Volts(3.3);
    let shown = format!("{rail}");
    println!("1. Display: {shown}  {}", mark(shown == "3.300 V", "\"3.300 V\""));
    let across = rail - Volts(2.0);
    println!("   rail − LED drop        = {across}  {}", mark(close(across.0, 1.3), "1.300 V"));
    println!("   rail + LED drop        = {}  {}", rail + Volts(2.0), mark(close((rail + Volts(2.0)).0, 5.3), "5.300 V"));
    println!("   rail × 0.5 (a divider) = {}  {}", rail * 0.5, mark(close((rail * 0.5).0, 1.65), "1.650 V"));
    let i = across / Ohms(220.0);
    println!("   Volts / Ohms → Amps:  I = {:.2} mA  {}", i.0 * 1000.0, mark(close(i.0, 1.3 / 220.0), "5.91 mA"));
    println!("   Volts / Amps → Ohms:  R = {:.1} Ω  {}", (across / i).0, mark(close((across / i).0, 220.0), "220.0 Ω"));
    println!("   Amps × Ohms → Volts:  V = {}  {}", i * Ohms(220.0), mark(close((i * Ohms(220.0)).0, 1.3), "1.300 V"));
    println!("   Volts × Amps → Watts: P = {:.2} mW in the resistor  {}", (across * i).0 * 1000.0, mark(close((across * i).0, 1.3 * 1.3 / 220.0), "7.68 mW"));
    // Volts(1.0) + Amps(1.0) would not even compile: the types keep the units apart.

    // 2: two sensors with different Output types, read through the same generic read_n
    let mut shunt = ShuntMonitor::new(Ohms(0.1), vec![Volts(0.010), Volts(0.025), Volts(0.040)]);
    let amps: Vec<f32> = read_n(&mut shunt, 4).iter().map(|a| a.0).collect();
    println!("2. ShuntMonitor, 4 reads (the 4th starts over) → {amps:.2?} A  {}",
        mark(amps.len() == 4 && amps.iter().zip([0.1, 0.25, 0.4, 0.1]).all(|(&a, b)| close(a, b)), "[0.10, 0.25, 0.40, 0.10]"));
    let mut meter = PowerMeter::new(vec![(Volts(5.0), Amps(0.2)), (Volts(5.0), Amps(0.5))]);
    let watts: Vec<f32> = read_n(&mut meter, 3).iter().map(|w| w.0).collect();
    println!("   PowerMeter, 3 reads → {watts:.2?} W  {}",
        mark(watts.len() == 3 && watts.iter().zip([1.0, 2.5, 1.0]).all(|(&a, b)| close(a, b)), "[1.00, 2.50, 1.00]"));

    // 3: conversions stored as plain function pointers
    println!("3. 37 °C = {:.2} K  {}", celsius_to_kelvin(37.0), mark(close(celsius_to_kelvin(37.0), 310.15), "310.15"));
    println!("   37 °C = {:.1} °F  {}", celsius_to_fahrenheit(37.0), mark(close(celsius_to_fahrenheit(37.0), 98.6), "98.6"));
    println!("   1650 mV = {:.3} V  {}", millivolts_to_volts(1650.0), mark(close(millivolts_to_volts(1650.0), 1.65), "1.650"));
    let names: Vec<&str> = conversion_table().iter().map(|(n, _)| *n).collect();
    println!("   conversion_table names: {names:?}  {}", mark(names == ["C->K", "C->F", "mV->V", "V->mV"], "[\"C->K\", \"C->F\", \"mV->V\", \"V->mV\"]"));
    let mv = convert("V->mV", 3.3);
    println!("   convert(\"V->mV\", 3.3) = {mv:?}  {}", mark(mv.is_some_and(|x| close(x, 3300.0)), "Some(3300.0)"));
    println!("   convert(\"K->C\", 300) = {:?}  {}", convert("K->C", 300.0), mark(convert("K->C", 300.0).is_none(), "None (not in the table)"));
    let chain: [Conversion; 2] = [millivolts_to_volts, celsius_to_kelvin];
    let chained = apply_chain(&chain, 25000.0);
    println!("   apply_chain([mV->V, C->K], 25000) = {chained:.2}  {}", mark(close(chained, 298.15), "298.15 (25000 → 25 → 298.15)"));
    println!("   apply_chain([], 7) = {}  {}", apply_chain(&[], 7.0), mark(apply_chain(&[], 7.0) == 7.0, "7"));

    // 4: the never type. checked_current calls halt() — which never returns — for a short circuit.
    let load = boti::slider("load resistor (Ω)", 1000.0, 0.0, 2000.0) as f32;
    println!("4. checked_current(3.3 V, {load:.0} Ω) …");
    let amps = checked_current(rail, Ohms(load)); // at 0 Ω the program stops here with "HALT: short circuit"
    println!("   → {:.2} mA", amps.0 * 1000.0);
}
