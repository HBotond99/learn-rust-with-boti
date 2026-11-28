// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };
    use SensorError::*;

    // Frames built with the provided crc8: raw 0x6666 is exactly 25.0 °C, 0xFFFF is 130 °C (too hot)
    let good = [0x66, 0x66, crc8(&[0x66, 0x66])];
    let corrupt = [0x66, 0x66, 0x00];
    let too_hot = [0xFF, 0xFF, crc8(&[0xFF, 0xFF])];

    // 1: a bus error becomes the sensor error with the same name
    let (n, t) = (SensorError::from(BusError::Nack), SensorError::from(BusError::Timeout));
    println!("1. from(BusError::Nack) → {n:?}, from(BusError::Timeout) → {t:?}  {}", mark(n == Nack && t == Timeout, "Nack, Timeout"));

    // 2: the messages a user would see
    let messages = [
        (Nack, "sensor did not acknowledge (NACK)"),
        (Timeout, "sensor timed out"),
        (CrcMismatch { expected: 0x92, got: 0x0A }, "CRC mismatch: expected 0x92, got 0x0A"),
        (OutOfRange(130.0), "temperature 130.0 °C out of range"),
        (BadConfig, "invalid alarm limit in config"),
    ];
    for (i, (e, want)) in messages.into_iter().enumerate() {
        let text = e.to_string();
        println!("{}{e:?} → \"{text}\"  {}", if i == 0 { "2. " } else { "   " }, mark(text == want, &format!("\"{want}\"")));
    }

    // 3: which faults are worth another try?
    let transient: Vec<bool> = [Nack, Timeout, CrcMismatch { expected: 0, got: 1 }, OutOfRange(130.0), BadConfig].iter().map(|e| e.is_transient()).collect();
    println!("3. is_transient for Nack, Timeout, CrcMismatch, OutOfRange, BadConfig → {transient:?}  {}", mark(transient == [true, true, true, false, false], "[true, true, true, false, false]"));

    // 4: check the CRC, convert, check the range
    let d = decode(good);
    println!("4. decode(good frame)    → {d:?}  {}", mark(d.is_ok_and(|t| (t - 25.0).abs() < 0.01), "Ok(25.0)"));
    let d = decode(corrupt);
    let want = CrcMismatch { expected: crc8(&[0x66, 0x66]), got: 0x00 };
    println!("   decode(bad CRC byte)  → {d:?}  {}", mark(d == Err(want), &format!("Err({want:?})")));
    let d = decode(too_hot);
    println!("   decode(0xFFFF frame)  → {d:?}  {}", mark(matches!(d, Err(OutOfRange(t)) if (t - 130.0).abs() < 0.01), "Err(OutOfRange(130.0))"));

    // 5: one bus read; `?` turns the BusError into a SensorError
    let mut bus = MockBus::new(vec![Ok(good)]);
    let r = read_temperature(&mut bus);
    println!("5. read_temperature(bus answers)  → {r:?} after {} read  {}", bus.reads, mark(r.is_ok_and(|t| (t - 25.0).abs() < 0.01) && bus.reads == 1, "Ok(25.0) after 1 read"));
    let mut bus = MockBus::new(vec![Err(BusError::Nack)]);
    let r = read_temperature(&mut bus);
    println!("   read_temperature(bus NACKs)    → {r:?}  {}", mark(r == Err(Nack), "Err(Nack)"));

    // 6: retry the transient faults, give up on the others
    let mut flaky = MockBus::new(vec![Err(BusError::Nack), Ok(corrupt), Ok(good)]);
    let r = read_with_retry(&mut flaky, 5);
    println!("6. flaky bus (NACK, bad CRC, good), 5 tries → {r:?} after {} reads  {}", flaky.reads, mark(r.is_ok() && flaky.reads == 3, "Ok(25.0) after 3 reads"));
    let mut dead = MockBus::new(vec![]);
    let r = read_with_retry(&mut dead, 3);
    println!("   dead bus, 3 tries → {r:?} after {} reads  {}", dead.reads, mark(r == Err(Timeout) && dead.reads == 3, "Err(Timeout) after 3 reads"));
    let mut hot = MockBus::new(vec![Ok(too_hot), Ok(good)]);
    let r = read_with_retry(&mut hot, 5);
    println!("   130 °C reading, 5 tries → {r:?} after {} read  {}", hot.reads, mark(matches!(r, Err(OutOfRange(_))) && hot.reads == 1, "Err(OutOfRange(130.0)) after 1 read: not worth retrying"));
    let mut once = MockBus::new(vec![Err(BusError::Nack), Ok(good)]);
    let r = read_with_retry(&mut once, 0);
    println!("   max_attempts 0 → {r:?} after {} read  {}", once.reads, mark(r == Err(Nack) && once.reads == 1, "Err(Nack) after 1 read (0 counts as 1)"));

    // 7: an alarm limit typed into a config file
    for (text, want) in [(" 38.5\n", "Ok(38.5)"), ("hot", "Err(BadConfig)"), ("150", "Err(OutOfRange(150.0))")] {
        let r = parse_alarm_limit(text);
        let shown = match r { Ok(v) => format!("Ok({v:?})"), Err(e) => format!("Err({e:?})") };
        let note = match r { Ok(_) => String::new(), Err(e) => format!("  → \"{e}\"") };
        println!("{}parse_alarm_limit({text:?}) → {shown}{note}  {}", if text == " 38.5\n" { "7. " } else { "   " }, mark(shown == want, want));
    }
}
