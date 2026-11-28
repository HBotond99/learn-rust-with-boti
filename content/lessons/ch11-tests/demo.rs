// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the slider under the Run output to give the simulated sensor another temperature: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let ok = |good: bool, expected: &str| if good { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1 · the mock bus: script two TMP102 answers, first in, first out
    let mut bus = MockI2c::new();
    println!("1. MockI2c::new() → {} writes recorded, {} answers queued", bus.writes().len(), bus.pending_reads());
    bus.queue_read(&[0x19, 0x00]); // the sensor's bytes for +25.0 °C
    bus.queue_read(&[0xE7, 0x00]); // and for −25.0 °C
    println!("   queue_read × 2 → pending_reads() = {}  {}", bus.pending_reads(), ok(bus.pending_reads() == 2, "2"));

    // 2 · the driver reads them back in the order they were queued
    let warm = read_temperature_c(&mut bus);
    let cold = read_temperature_c(&mut bus);
    println!("2. read_temperature_c, bytes 19 00 → {warm:?} °C  {}", ok(warm == Ok(25.0), "Ok(25.0)"));
    println!("   read_temperature_c, bytes E7 00 → {cold:?} °C  {}", ok(cold == Ok(-25.0), "Ok(-25.0) (signed!)"));
    let none = read_temperature_c(&mut bus);
    println!("   nothing queued any more         → {none:?}  {}", ok(none == Err(I2cError::NoResponseQueued), "Err(NoResponseQueued)"));

    // the simulated sensor: turn the slider's temperature into the two bytes a real TMP102 would send
    let t = boti::slider("sensor temperature (°C)", 21.5, -40.0, 125.0) as f32;
    let raw = ((t / 0.0625).round() as i16) << 4; // 12-bit two's complement in the top bits
    let [hi, lo] = raw.to_be_bytes();
    bus.queue_read(&[hi, lo]);
    println!("   slider: {t:.2} °C → sensor sends {hi:02X} {lo:02X} → you decode {:?} °C", read_temperature_c(&mut bus));

    // put the sensor to sleep, then make the next transaction fail with a NACK
    let sleep = enter_shutdown(&mut bus);
    println!("   enter_shutdown()                  → {sleep:?}  {}", ok(sleep == Ok(()), "Ok(())"));
    bus.fail_next();
    let nack = enter_shutdown(&mut bus);
    println!("   fail_next(), enter_shutdown()     → {nack:?}  {}", ok(nack == Err(I2cError::Nack), "Err(Nack)"));

    // everything the driver put on the bus: 4 pointer writes + 1 shutdown (the NACKed one isn't recorded)
    println!("   writes() — what the driver sent:");
    for (addr, bytes) in bus.writes() {
        println!("      to 0x{addr:02X}: {bytes:02X?}");
    }
    let expected: Vec<(u8, Vec<u8>)> = vec![
        (0x48, vec![0x00]), (0x48, vec![0x00]), (0x48, vec![0x00]), (0x48, vec![0x00]), (0x48, vec![0x01, 0x61, 0xA0]),
    ];
    println!("   {} writes recorded  {}", bus.writes().len(), ok(bus.writes() == expected.as_slice(), "4 × [00] then [01, 61, A0]"));

    // 3 · the test helper: Ok when close enough, an Err naming both values otherwise, and NaN never passes
    let a = assert_close(25.0, 25.004, 0.01);
    let b = assert_close(25.0, 24.0, 0.5);
    let c = assert_close(f32::NAN, 0.0, 1.0);
    println!("3. assert_close(25.0, 25.004, 0.01) → {a:?}  {}", ok(a.is_ok(), "Ok(())"));
    println!("   assert_close(25.0, 24.0, 0.5)    → {b:?}  {}", ok(matches!(&b, Err(m) if m.contains("25") && m.contains("24")), "Err naming 25 and 24"));
    println!("   assert_close(NaN, 0.0, 1.0)      → {c:?}  {}", ok(c.is_err(), "Err (NaN must fail)"));

    // 4 · your own tests run with Ctrl+Enter, not here
    println!("4. your two #[test] functions: press Ctrl+Enter to run them");
}
