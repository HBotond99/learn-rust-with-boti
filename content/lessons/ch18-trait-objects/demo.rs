// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    // ✓ when the answer matches the task, otherwise what it should have been
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };
    let close = |a: f32, b: f32| (a - b).abs() < 1e-4;

    // 1: two concrete sensors. The probe warms up by 0.1 °C every time it is read.
    let mut probe = Thermistor { name: String::from("t_core"), celsius: 37.0, drift_per_read: 0.1 };
    let mut light = Photodiode { name: String::from("ambient"), volts: 0.8 };
    let first = probe.read();
    let second = probe.read();
    println!("1. {} reads {first:.1} then {second:.1} {}  {}", probe.name(), probe.unit(),
        mark(close(first, 37.0) && close(second, 37.1) && probe.unit() == "°C", "37.0 then 37.1 °C (read first, then drift)"));
    let v = light.read();
    println!("   {} reads {v:.1} {}  {}", light.name(), light.unit(), mark(close(v, 0.8) && light.unit() == "V", "0.8 V (default unit)"));

    // 2: sensors chosen at runtime by a string, e.g. from a config file
    let mut bus: Vec<Box<dyn Sensor>> = Vec::new();
    for (kind, name) in [("thermistor", "t_skin"), ("photodiode", "pulse_ox"), ("barometer", "p_air")] {
        let s = sensor_from_config(kind, name);
        let ok = s.is_some() == (kind != "barometer");
        println!("2. sensor_from_config({kind:?}) → {}  {}", if s.is_some() { "Some(sensor)" } else { "None" },
            mark(ok, if kind == "barometer" { "None (unknown kind)" } else { "Some" }));
        if let Some(s) = s {
            bus.push(s);
        }
    }
    bus.push(Box::new(probe)); // the warming probe joins the bus: three different types behind one Box<dyn Sensor>

    // 3: one read of every sensor, whatever type it is
    let lines = poll_all(&mut bus);
    let expected = ["t_skin: 25.0 °C", "pulse_ox: 1.2 V", "t_core: 37.2 °C"];
    for (i, want) in expected.iter().enumerate() {
        let got = lines.get(i).map(|s| s.as_str()).unwrap_or("(missing)");
        println!("3. poll_all line {}: {got:<18} {}", i + 1, mark(got == *want, want));
    }

    // 4: the same generic function, once on a concrete type, once on a trait object
    let mut room = Thermistor { name: String::from("t_room"), celsius: 21.0, drift_per_read: 0.5 };
    let avg_room = average_reading(&mut room, 4);
    println!("4. average of 4 reads of t_room (21.0, 21.5, 22.0, 22.5) → {avg_room:.2} °C  {}", mark(close(avg_room, 21.75), "21.75"));
    let avg_bus = average_reading(bus[0].as_mut(), 3);
    println!("   average of 3 reads of bus[0] (a &mut dyn Sensor) → {avg_bus:.2}  {}", mark(close(avg_bus, 25.0), "25.00"));
    println!("   average of 0 reads → {}  {}", average_reading(&mut room, 0), mark(average_reading(&mut room, 0) == 0.0, "0"));

    // 5: the states on their own: each next() consumes the old Box and hands back the new state
    let s: Box<dyn State> = Box::new(Idle);
    let s = s.next(Event::Start);
    let rec_name = s.name();
    let s = s.next(Event::Stop);
    println!("5. Idle --Start--> {rec_name} --Stop--> {}  {}", s.name(), mark(rec_name == "Recording" && s.name() == "Review", "Recording, then Review"));

    // 6: the Recorder owns the current state and swaps it on every event
    let mut rec = Recorder::new();
    println!("6. Recorder::new() starts in {}  {}", rec.state_name(), mark(rec.state_name() == "Idle", "Idle"));
    let script = [
        (Event::Export, "Idle"),       // nothing to export yet: stays Idle
        (Event::Start, "Recording"),
        (Event::Stop, "Review"),
        (Event::Start, "Review"),      // not allowed in Review: stays
        (Event::Export, "Idle"),
        (Event::Start, "Recording"),
        (Event::Discard, "Idle"),
    ];
    for (event, want) in script {
        rec.handle(event);
        let ok = rec.state_name() == want && rec.is_recording() == (want == "Recording");
        println!("   {:<8} → {:<9} recording: {:<5}  {}", format!("{event:?}"), rec.state_name(), rec.is_recording(), mark(ok, want));
    }
}
