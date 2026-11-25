use task::*;

fn viz(name: &str, json: String) {
    if let Ok(dir) = std::env::var("VIZ_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")), json);
    }
}

fn join(v: &[f32]) -> String {
    v.iter()
        .map(|x| if x.is_finite() { format!("{x:.3}") } else { "null".into() })
        .collect::<Vec<_>>()
        .join(",")
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4 * (1.0 + b.abs())
}

#[test]
fn ohms_law_with_operators() {
    let i: Amps = Volts(3.3) / Ohms(330.0);
    assert!(close(i.0, 0.01), "3.3 V / 330 Ω should be 10 mA, got {} A", i.0);
    let r: Ohms = Volts(5.0) / Amps(0.02);
    assert!(close(r.0, 250.0), "5 V / 20 mA should be 250 Ω, got {} Ω", r.0);
    let v: Volts = Amps(0.5) * Ohms(10.0);
    assert!(close(v.0, 5.0), "0.5 A × 10 Ω should be 5 V, got {} V", v.0);
}

#[test]
fn power_is_volts_times_amps() {
    let p: Watts = Volts(12.0) * Amps(1.5);
    assert!(close(p.0, 18.0), "12 V × 1.5 A should be 18 W, got {} W", p.0);
}

#[test]
fn volts_add_sub_and_scale() {
    let rail = Volts(3.3) + Volts(1.7);
    assert_eq!(rail, Volts(5.0), "3.3 V + 1.7 V");
    let drop = Volts(5.0) - Volts(4.3);
    assert!(close(drop.0, 0.7), "5.0 V − 4.3 V should be 0.7 V, got {}", drop.0);
    let divided = Volts(12.0) * 0.25;
    assert_eq!(divided, Volts(3.0), "a 1:4 voltage divider: 12 V × 0.25");
    assert_eq!(format!("{}", Volts(3.3)), "3.300 V", "Display shows 3 decimals and the unit");
}

#[test]
fn shunt_monitor_reads_current_and_wraps_around() {
    let mut s = ShuntMonitor::new(Ohms(0.1), vec![Volts(0.010), Volts(0.025), Volts(0.050)]);
    let currents: Vec<Amps> = read_n(&mut s, 5);
    let got: Vec<f32> = currents.iter().map(|a| a.0).collect();
    let want = [0.1, 0.25, 0.5, 0.1, 0.25];
    for (g, w) in got.iter().zip(want) {
        assert!(close(*g, w), "shunt readings: got {got:?}, want {want:?} (I = V/R, then start over)");
    }
}

#[test]
fn power_meter_has_watts_as_output_type() {
    let mut m = PowerMeter::new(vec![(Volts(5.0), Amps(0.1)), (Volts(5.0), Amps(0.4))]);
    // the associated type makes this a Vec<Watts>, checked at compile time
    let p: Vec<Watts> = read_n(&mut m, 3);
    assert!(close(p[0].0, 0.5) && close(p[1].0, 2.0) && close(p[2].0, 0.5), "got {p:?}");

    // a motor driver drawing a ramping current from a 12 V rail
    let samples: Vec<(Volts, Amps)> = (0..50).map(|k| (Volts(12.0), Amps(k as f32 * 0.04))).collect();
    let mut motor = PowerMeter::new(samples);
    let watts: Vec<f32> = read_n(&mut motor, 50).iter().map(|w| w.0).collect();
    viz(
        "1_power",
        format!(
            r#"{{"kind":"plot","title":"PowerMeter::read() — motor spin-up on a 12 V rail","xLabel":"sample","yLabel":"W","series":[{{"name":"P = V × I","data":[{}]}}]}}"#,
            join(&watts)
        ),
    );
    assert!(close(watts[49], 12.0 * 49.0 * 0.04), "last sample: 12 V × 1.96 A");
}

#[test]
fn conversion_table_of_fn_pointers() {
    let t = conversion_table();
    let names: Vec<&str> = t.iter().map(|(n, _)| *n).collect();
    for n in ["C->K", "C->F", "mV->V", "V->mV"] {
        assert!(names.contains(&n), "conversion_table() is missing {n:?}, has {names:?}");
    }
    assert!(close(convert("C->K", 37.0).unwrap(), 310.15), "37 °C body temperature = 310.15 K");
    assert!(close(convert("C->F", 100.0).unwrap(), 212.0), "100 °C = 212 °F");
    assert!(close(convert("mV->V", 1650.0).unwrap(), 1.65), "1650 mV = 1.65 V");
    assert!(close(convert("V->mV", 3.3).unwrap(), 3300.0), "3.3 V = 3300 mV");
    assert_eq!(convert("psi->bar", 1.0), None, "unknown names give None");
}

#[test]
fn chain_applies_conversions_in_order() {
    let chain: [Conversion; 2] = [millivolts_to_volts, |v| v * 100.0]; // LM35: 10 mV/°C
    assert!(close(apply_chain(&chain, 250.0), 25.0), "250 mV from an LM35 is 25 °C");
    let chain2: Vec<Conversion> = vec![celsius_to_kelvin];
    assert!(close(apply_chain(&chain2, 0.0), 273.15));
    assert!(close(apply_chain(&[], 42.0), 42.0), "an empty chain returns the input");
}

#[test]
fn checked_current_divides_normally() {
    let i = checked_current(Volts(3.3), Ohms(1000.0));
    assert!(close(i.0, 0.0033), "3.3 V / 1 kΩ = 3.3 mA, got {}", i.0);
}

#[test]
#[should_panic(expected = "HALT: short circuit")]
fn zero_resistance_halts() {
    let _ = checked_current(Volts(3.3), Ohms(0.0));
}
