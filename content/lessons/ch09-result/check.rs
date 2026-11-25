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

/// Deterministic pseudo-random noise in [-0.5, 0.5)
struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32 - 0.5
    }
}

/// A valid sensor frame for a raw 16-bit reading
fn frame(raw: u16) -> [u8; 3] {
    let [msb, lsb] = raw.to_be_bytes();
    [msb, lsb, crc8(&[msb, lsb])]
}

/// Raw value for a temperature (inverse of the SHT3x formula)
fn raw_for(t: f32) -> u16 {
    ((t + 45.0) / 175.0 * 65535.0).round() as u16
}

#[test]
fn decode_converts_valid_frames() {
    assert_eq!(crc8(&[0xBE, 0xEF]), 0x92, "sanity: the datasheet CRC example");
    let t = decode([0x66, 0x66, crc8(&[0x66, 0x66])]);
    assert!(matches!(t, Ok(x) if (x - 25.0).abs() < 0.01), "raw 0x6666 → −45 + 175 × 0.4 = 25.0 °C, got {t:?}");
    let t = decode(frame(raw_for(36.6)));
    assert!(matches!(t, Ok(x) if (x - 36.6).abs() < 0.01), "body temperature frame, got {t:?}");
    assert!(decode(frame(1873)).is_ok(), "−39.997 °C is inside −40..=125");
    assert!(decode(frame(63662)).is_ok(), "124.998 °C is inside −40..=125");
}

#[test]
fn decode_reports_crc_mismatch_with_both_values() {
    let mut f = frame(0x6666);
    let good = f[2];
    f[1] ^= 0x04; // one bit flipped on the bus
    let expected = crc8(&f[..2]);
    assert_eq!(
        decode(f),
        Err(SensorError::CrcMismatch { expected, got: good }),
        "a flipped data bit must be caught by the CRC; expected = CRC of the received bytes, got = received CRC byte"
    );
}

#[test]
fn decode_rejects_physically_impossible_values() {
    assert_eq!(decode(frame(0)), Err(SensorError::OutOfRange(-45.0)), "raw 0 → −45 °C, below the −40 °C spec");
    assert_eq!(decode(frame(0xFFFF)), Err(SensorError::OutOfRange(130.0)), "raw 0xFFFF → 130 °C, above the 125 °C spec");
    assert!(matches!(decode(frame(1872)), Err(SensorError::OutOfRange(_))), "−40.001 °C is just outside the range");
}

#[test]
fn bus_errors_convert_through_question_mark() {
    assert_eq!(SensorError::from(BusError::Nack), SensorError::Nack, "From<BusError>: Nack → Nack");
    assert_eq!(SensorError::from(BusError::Timeout), SensorError::Timeout, "From<BusError>: Timeout → Timeout");
    let mut bus = MockBus::new(vec![Err(BusError::Nack), Err(BusError::Timeout), Ok(frame(0x6666))]);
    assert_eq!(read_temperature(&mut bus), Err(SensorError::Nack), "bus NACK propagates via ?");
    assert_eq!(read_temperature(&mut bus), Err(SensorError::Timeout), "bus timeout propagates via ?");
    assert!(read_temperature(&mut bus).is_ok(), "a good frame decodes");
    assert_eq!(bus.reads, 3, "read_temperature must read the bus exactly once per call");
}

#[test]
fn errors_display_human_readable_messages() {
    assert_eq!(SensorError::Nack.to_string(), "sensor did not acknowledge (NACK)");
    assert_eq!(SensorError::Timeout.to_string(), "sensor timed out");
    assert_eq!(
        SensorError::CrcMismatch { expected: 0x92, got: 0x0A }.to_string(),
        "CRC mismatch: expected 0x92, got 0x0A",
        "hex with 2 uppercase digits"
    );
    assert_eq!(SensorError::OutOfRange(130.0).to_string(), "temperature 130.0 °C out of range", "1 decimal");
    assert_eq!(SensorError::BadConfig.to_string(), "invalid alarm limit in config");
}

#[test]
fn transient_errors_are_classified() {
    assert!(SensorError::Nack.is_transient(), "a NACK can be a busy sensor: retry");
    assert!(SensorError::Timeout.is_transient(), "a timeout can be bus noise: retry");
    assert!(SensorError::CrcMismatch { expected: 1, got: 2 }.is_transient(), "a CRC error is a corrupted transfer: retry");
    assert!(!SensorError::OutOfRange(130.0).is_transient(), "a valid frame with an impossible value won't fix itself");
    assert!(!SensorError::BadConfig.is_transient(), "bad configuration won't fix itself");
}

#[test]
fn retry_stops_at_first_success_or_hard_error() {
    let mut bad_crc = frame(raw_for(21.0));
    bad_crc[2] ^= 0xFF;
    let mut bus = MockBus::new(vec![Err(BusError::Nack), Err(BusError::Timeout), Ok(bad_crc), Ok(frame(raw_for(21.0)))]);
    let t = read_with_retry(&mut bus, 5);
    assert!(matches!(t, Ok(x) if (x - 21.0).abs() < 0.01), "three transient faults, then a good read → Ok(21.0), got {t:?}");
    assert_eq!(bus.reads, 4, "stop reading as soon as a read succeeds");

    let mut bus = MockBus::new(vec![Ok(frame(0xFFFF)), Ok(frame(raw_for(21.0)))]);
    assert_eq!(read_with_retry(&mut bus, 5), Err(SensorError::OutOfRange(130.0)), "out-of-range is not transient: return it immediately");
    assert_eq!(bus.reads, 1, "no retry after a non-transient error");
}

#[test]
fn retry_gives_up_with_the_last_error() {
    let mut bus = MockBus::new(vec![Err(BusError::Timeout), Err(BusError::Timeout), Err(BusError::Nack), Ok(frame(0x6666))]);
    assert_eq!(read_with_retry(&mut bus, 3), Err(SensorError::Nack), "after 3 failed attempts, return the last error");
    assert_eq!(bus.reads, 3, "max_attempts = 3 means exactly 3 reads");

    let mut bus = MockBus::new(vec![Err(BusError::Nack)]);
    assert_eq!(read_with_retry(&mut bus, 0), Err(SensorError::Nack), "max_attempts 0 still makes one attempt");
    assert_eq!(bus.reads, 1);

    // a fault-tolerant temperature log: random transient faults, 3 attempts per sample
    let mut rng = Lcg(5);
    let (mut log, mut faults) = (Vec::new(), Vec::new());
    let (mut last_good, mut gave_up) = (20.0f32, 0);
    for i in 0..200 {
        let true_t = 20.0 + 15.0 * (1.0 - (-(i as f32) / 60.0).exp());
        let mut script = Vec::new();
        let mut failed_tries = 0.0;
        for _ in 0..3 {
            let r = rng.next();
            script.push(if r < -0.3 {
                Err(BusError::Nack)
            } else if r < -0.15 {
                let mut f = frame(raw_for(true_t));
                f[2] ^= 0x10;
                Ok(f)
            } else {
                Ok(frame(raw_for(true_t)))
            });
        }
        for s in &script {
            match s {
                Ok(f) if decode(*f).is_ok() => break,
                _ => failed_tries += 1.0,
            }
        }
        let mut bus = MockBus::new(script);
        match read_with_retry(&mut bus, 3) {
            Ok(t) => last_good = t,
            Err(e) => {
                assert!(e.is_transient(), "only transient faults were injected, got {e}");
                gave_up += 1;
            }
        }
        log.push(last_good);
        faults.push(failed_tries);
    }
    viz(
        "1_log",
        format!(
            r#"{{"kind":"plot","title":"Heater warm-up logged with read_with_retry(3) — {gave_up} samples held at last good value","xLabel":"sample","series":[{{"name":"temperature °C","data":[{}]}},{{"name":"failed attempts","data":[{}],"step":true}}]}}"#,
            join(&log),
            join(&faults)
        ),
    );
    let final_t = 20.0 + 15.0 * (1.0 - (-199.0f32 / 60.0).exp());
    assert!((log[199] - final_t).abs() < 0.5, "the log should follow the warm-up to ~{final_t:.1} °C despite faults, got {:.2}", log[199]);
    assert!(gave_up < 20, "with 3 attempts most samples should get through, {gave_up} of 200 gave up");
}

#[test]
fn alarm_limit_parsing_maps_errors() {
    assert_eq!(parse_alarm_limit("38.5"), Ok(38.5));
    assert_eq!(parse_alarm_limit("  -10 \r\n"), Ok(-10.0), "surrounding whitespace is ignored");
    assert_eq!(parse_alarm_limit("38,5"), Err(SensorError::BadConfig), "ParseFloatError → BadConfig via map_err");
    assert_eq!(parse_alarm_limit(""), Err(SensorError::BadConfig), "empty string is not a number");
    assert_eq!(parse_alarm_limit("200"), Err(SensorError::OutOfRange(200.0)), "a limit outside −40..=125 °C can never trigger");
}
