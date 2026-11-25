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

/// A strict reference "TMP102" written by the test author, to check your driver
/// independently of your mock: it panics on anything a real TMP102 read would not do.
struct StrictTmp102 {
    raw: [u8; 2],
    reads: u32,
}
impl I2c for StrictTmp102 {
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), I2cError> {
        panic!("read_temperature_c should not use a plain write (got addr {addr:#04x}, {bytes:02x?})");
    }
    fn write_read(&mut self, addr: u8, bytes: &[u8], buffer: &mut [u8]) -> Result<(), I2cError> {
        assert_eq!(addr, 0x48, "TMP102 lives at address 0x48");
        assert_eq!(bytes, &[0x00], "select the temperature register with pointer byte 0x00");
        assert_eq!(buffer.len(), 2, "the temperature register is 2 bytes");
        buffer.copy_from_slice(&self.raw);
        self.reads += 1;
        Ok(())
    }
}

/// TMP102 encoding of a temperature (what the real chip would send)
fn encode(t: f32) -> [u8; 2] {
    let raw = (t / 0.0625).round() as i16;
    (raw << 4).to_be_bytes()
}

#[test]
fn mock_records_writes_in_order() {
    let mut bus = MockI2c::new();
    assert!(bus.writes().is_empty(), "a new mock has recorded nothing");
    assert_eq!(bus.pending_reads(), 0, "a new mock has no queued answers");
    bus.write(0x48, &[0x01, 0x60]).unwrap();
    bus.write(0x1D, &[0x2A]).unwrap();
    assert_eq!(bus.writes(), &[(0x48, vec![0x01, 0x60]), (0x1D, vec![0x2A])], "writes as (address, bytes) in call order");
}

#[test]
fn mock_replays_queued_answers_first_in_first_out() {
    let mut bus = MockI2c::new();
    bus.queue_read(&[0x19, 0x00]);
    bus.queue_read(&[0x7F]);
    assert_eq!(bus.pending_reads(), 2);
    let mut two = [0u8; 2];
    bus.write_read(0x48, &[0x00], &mut two).unwrap();
    assert_eq!(two, [0x19, 0x00], "first queued answer comes out first");
    let mut one = [0u8; 1];
    bus.write_read(0x48, &[0x03], &mut one).unwrap();
    assert_eq!(one, [0x7F]);
    assert_eq!(bus.writes(), &[(0x48, vec![0x00]), (0x48, vec![0x03])], "the write half of write_read is recorded");
    assert_eq!(bus.pending_reads(), 0);
    assert_eq!(bus.write_read(0x48, &[0x00], &mut one), Err(I2cError::NoResponseQueued), "nothing queued → NoResponseQueued");
}

#[test]
fn mock_fail_next_nacks_exactly_once() {
    let mut bus = MockI2c::new();
    bus.queue_read(&[0xAB]);
    bus.fail_next();
    let mut b = [0u8; 1];
    assert_eq!(bus.write_read(0x48, &[0x00], &mut b), Err(I2cError::Nack), "the next transaction must be NACKed");
    assert_eq!(bus.pending_reads(), 1, "a NACKed transaction must not consume the queued answer");
    assert!(bus.writes().is_empty(), "a NACKed transaction records nothing");
    assert_eq!(bus.write_read(0x48, &[0x00], &mut b), Ok(()), "only ONE transaction fails");
    assert_eq!(b, [0xAB]);
    bus.fail_next();
    assert_eq!(bus.write(0x48, &[0x01]), Err(I2cError::Nack), "fail_next works for write too");
    assert_eq!(bus.write(0x48, &[0x01]), Ok(()));
}

#[test]
#[should_panic(expected = "MockI2c")]
fn mock_panics_loudly_on_length_mismatch() {
    let mut bus = MockI2c::new();
    bus.queue_read(&[1, 2, 3]);
    let mut two = [0u8; 2];
    let _ = bus.write_read(0x48, &[0x00], &mut two);
}

#[test]
fn driver_decodes_tmp102_codes() {
    let cases: [([u8; 2], f32); 7] = [
        ([0x19, 0x00], 25.0),
        ([0xE7, 0x00], -25.0),
        ([0x00, 0x10], 0.0625),
        ([0xFF, 0xF0], -0.0625),
        ([0x7F, 0xF0], 127.9375),
        ([0xC9, 0x00], -55.0),
        ([0x00, 0x00], 0.0),
    ];
    for (raw, want) in cases {
        let mut chip = StrictTmp102 { raw, reads: 0 };
        let t = read_temperature_c(&mut chip).expect("the strict mock never fails");
        assert_eq!(chip.reads, 1, "exactly one bus transaction per reading");
        assert!((t - want).abs() < 1e-6, "raw {raw:02X?} should decode to {want} °C, got {t}");
    }
}

#[test]
fn driver_through_your_mock_follows_a_warm_up_curve() {
    // an incubator warming from -20 °C to 37 °C; your mock serves the codes, your driver decodes them
    let truth: Vec<f32> = (0..120).map(|i| 37.0 - 57.0 * (-(i as f32) / 30.0).exp()).collect();
    let mut bus = MockI2c::new();
    for &t in &truth {
        bus.queue_read(&encode(t));
    }
    let mut decoded = Vec::new();
    for _ in 0..truth.len() {
        decoded.push(read_temperature_c(&mut bus).expect("one answer was queued per reading"));
    }
    viz(
        "1_warmup",
        format!(
            r#"{{"kind":"plot","title":"TMP102 warm-up: true temperature vs. read_temperature_c() through your MockI2c","xLabel":"reading","yLabel":"°C","series":[{{"name":"true","data":[{}]}},{{"name":"decoded","data":[{}],"step":true}}],"hlines":[{{"y":0,"label":"0 °C"}}]}}"#,
            join(&truth),
            join(&decoded)
        ),
    );
    assert_eq!(bus.pending_reads(), 0, "every queued answer should be used");
    assert_eq!(bus.writes().len(), 120, "one pointer write per reading");
    assert!(bus.writes().iter().all(|w| w == &(0x48, vec![0x00])), "every reading selects register 0x00 at 0x48");
    for (i, (&d, &t)) in decoded.iter().zip(&truth).enumerate() {
        assert!((d - t).abs() <= 0.0313, "reading {i}: decoded {d} °C, true {t:.4} °C (resolution is 0.0625 °C)");
    }
}

#[test]
fn driver_passes_bus_errors_on_and_shuts_down() {
    let mut bus = MockI2c::new();
    bus.fail_next();
    assert_eq!(read_temperature_c(&mut bus), Err(I2cError::Nack), "a NACK must be returned, not turned into 0 °C");
    assert_eq!(read_temperature_c(&mut bus), Err(I2cError::NoResponseQueued), "nothing queued → the error is passed on");
    enter_shutdown(&mut bus).expect("shutdown write should succeed");
    assert_eq!(bus.writes().last(), Some(&(0x48, vec![0x01, 0x61, 0xA0])), "config register 0x01 with the SD bit: 0x61 0xA0");
    bus.fail_next();
    assert_eq!(enter_shutdown(&mut bus), Err(I2cError::Nack));
}

#[test]
fn assert_close_accepts_within_tolerance_and_explains_failures() {
    assert_eq!(assert_close(25.0, 25.0, 0.0), Ok(()), "equal values pass even with zero tolerance");
    assert_eq!(assert_close(25.05, 25.0, 0.1), Ok(()));
    assert_eq!(assert_close(24.75, 25.0, 0.25), Ok(()), "the tolerance is inclusive (|Δ| <= tol)");
    match assert_close(24.5, 25.0, 0.1) {
        Ok(()) => panic!("24.5 vs 25.0 with tol 0.1 must fail"),
        Err(msg) => {
            assert!(msg.contains("24.5"), "the message should contain the actual value 24.5: {msg:?}");
            assert!(msg.contains("25"), "the message should contain the expected value 25: {msg:?}");
        }
    }
    assert!(assert_close(f32::NAN, 25.0, 1.0).is_err(), "NaN must never be 'close' to anything");
    assert!(assert_close(-25.0, 25.0, 1.0).is_err(), "a sign error must fail");
}

#[test]
fn a_result_test_built_on_your_helpers() -> Result<(), String> {
    let mut bus = MockI2c::new();
    bus.queue_read(&encode(36.6));
    let t = read_temperature_c(&mut bus).map_err(|e| format!("bus error: {e:?}"))?;
    assert_close(t, 36.625, 1e-6)?; // 36.6 °C is stored as 586 × 0.0625 = 36.625 °C
    Ok(())
}
