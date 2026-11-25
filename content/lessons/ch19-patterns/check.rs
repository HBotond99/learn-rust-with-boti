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

/// Build a valid frame: [0xAA, len, kind, payload…, checksum]
fn frame(kind: u8, payload: &[u8]) -> Vec<u8> {
    let mut f = vec![0xAA, payload.len() as u8, kind];
    f.extend_from_slice(payload);
    let sum = f[1..].iter().fold(0u8, |a, &b| a.wrapping_add(b));
    f.push(sum);
    f
}

#[test]
fn checksum_is_a_wrapping_sum() {
    assert_eq!(checksum(&[]), 0, "empty → 0");
    assert_eq!(checksum(&[1, 2, 3]), 6);
    assert_eq!(checksum(&[0xFF, 0x02]), 0x01, "0xFF + 0x02 wraps to 0x01 (no overflow panic)");
    assert_eq!(checksum(&[0x80; 4]), 0x00);
}

#[test]
fn decodes_every_message_kind() {
    assert_eq!(decode(&frame(0x00, &[])), Ok(Message::Ping));
    assert_eq!(
        decode(&frame(0x01, &[2, 0x0E, 0x80])),
        Ok(Message::Temperature { sensor: 2, centi_c: 3712 }),
        "0x0E80 = 3712 → 37.12 °C (big-endian)"
    );
    assert_eq!(
        decode(&frame(0x01, &[0, 0xFF, 0x06])),
        Ok(Message::Temperature { sensor: 0, centi_c: -250 }),
        "0xFF06 is -250 as i16: use i16::from_be_bytes"
    );
    assert_eq!(decode(&frame(0x02, &[72])), Ok(Message::HeartRate(72)));
    assert_eq!(
        decode(&frame(0x03, &[0x00, 0x10, 0xFF, 0xF0, 0x40, 0x00])),
        Ok(Message::Accel { x: 16, y: -16, z: 16384 })
    );
}

#[test]
fn rejects_frames_with_a_broken_envelope() {
    assert_eq!(decode(&[]), Err(DecodeError::TooShort), "empty frame");
    assert_eq!(decode(&[0x55, 1, 2, 3, 4]), Err(DecodeError::BadSync(0x55)), "first byte must be 0xAA");
    assert_eq!(decode(&[0x00]), Err(DecodeError::BadSync(0x00)), "a wrong sync byte is reported even when short");
    assert_eq!(decode(&[0xAA]), Err(DecodeError::TooShort));
    assert_eq!(decode(&[0xAA, 0x00, 0x00]), Err(DecodeError::TooShort), "minimum frame is 4 bytes");
    assert_eq!(
        decode(&[0xAA, 5, 0x02, 72, 0x4F]),
        Err(DecodeError::BadLength { declared: 5, actual: 1 }),
        "len says 5 payload bytes, the frame carries 1"
    );
    let mut f = frame(0x02, &[72]);
    let good = f[4];
    f[4] = good ^ 0x01;
    assert_eq!(
        decode(&f),
        Err(DecodeError::BadChecksum { computed: good, received: good ^ 0x01 }),
        "a flipped bit in the checksum must be caught"
    );
}

#[test]
fn rejects_bad_payloads() {
    assert_eq!(decode(&frame(0x7F, &[1, 2])), Err(DecodeError::UnknownKind(0x7F)), "kind 0x7F doesn't exist");
    assert_eq!(
        decode(&frame(0x01, &[2, 0x0E])),
        Err(DecodeError::PayloadSize { kind: 0x01, len: 2 }),
        "temperature needs exactly 3 payload bytes"
    );
    assert_eq!(decode(&frame(0x00, &[9])), Err(DecodeError::PayloadSize { kind: 0x00, len: 1 }), "ping has no payload");
    assert_eq!(decode(&frame(0x03, &[0; 4])), Err(DecodeError::PayloadSize { kind: 0x03, len: 4 }));
    assert_eq!(decode(&frame(0x02, &[10])), Err(DecodeError::OutOfRange(10)), "10 bpm is not plausible");
    assert_eq!(decode(&frame(0x02, &[251])), Err(DecodeError::OutOfRange(251)));
    assert_eq!(decode(&frame(0x02, &[20])), Ok(Message::HeartRate(20)), "20 is the lowest valid bpm");
    assert_eq!(decode(&frame(0x02, &[250])), Ok(Message::HeartRate(250)), "250 is the highest valid bpm");
}

#[test]
fn stream_resyncs_after_garbage_and_skips_partial_frames() {
    let mut bytes = vec![0x00, 0x13, 0x37];
    bytes.extend(frame(0x02, &[64]));
    bytes.push(0x55);
    let mut bad = frame(0x01, &[1, 0x0E, 0x10]);
    bad[3] ^= 0xFF; // corrupted in transit
    bytes.extend(&bad);
    bytes.extend(frame(0x00, &[]));
    bytes.extend(&frame(0x03, &[0; 6])[..5]); // cut off mid-frame

    let out = decode_stream(&bytes);
    assert_eq!(out.len(), 3, "2 good frames + 1 corrupted; garbage skipped, the partial frame at the end ignored");
    assert_eq!(out[0], Ok(Message::HeartRate(64)));
    assert!(matches!(out[1], Err(DecodeError::BadChecksum { .. })), "the corrupted frame is reported, got {:?}", out[1]);
    assert_eq!(out[2], Ok(Message::Ping));

    assert!(decode_stream(&[]).is_empty(), "empty stream");
    assert!(decode_stream(&[0x01, 0x02, 0x03]).is_empty(), "only garbage");
    assert!(decode_stream(&[0xAA]).is_empty(), "a lone sync byte is an incomplete frame");
}

#[test]
fn stream_of_heart_rate_frames() {
    let mut rng = Lcg(19);
    let mut bytes = Vec::new();
    let mut sent = Vec::new();
    for i in 0..80 {
        let bpm = (75.0 + 25.0 * (i as f32 / 12.0).sin() + 6.0 * rng.next()) as u8;
        sent.push(bpm);
        bytes.extend(frame(0x02, &[bpm]));
        if i % 7 == 3 {
            bytes.push(0x42); // line noise
        }
    }
    let decoded: Vec<f32> = decode_stream(&bytes)
        .iter()
        .map(|r| match r {
            Ok(Message::HeartRate(b)) => *b as f32,
            _ => f32::NAN,
        })
        .collect();
    viz(
        "1_hr",
        format!(
            r#"{{"kind":"plot","title":"80 heart-rate frames with line noise, decoded by your decode_stream()","xLabel":"frame","yLabel":"bpm","series":[{{"name":"decoded bpm","data":[{}]}}],"hlines":[{{"y":100,"label":"tachycardia"}},{{"y":60,"label":"bradycardia"}}]}}"#,
            join(&decoded)
        ),
    );
    let expected: Vec<f32> = sent.iter().map(|&b| b as f32).collect();
    assert_eq!(decoded, expected, "every frame must be decoded, in order, despite the noise bytes");
}

#[test]
fn temperatures_are_classified_by_range() {
    use TempClass::*;
    let cases = [
        (i16::MIN, Hypothermia),
        (3499, Hypothermia),
        (3500, Normal),
        (3712, Normal),
        (3749, Normal),
        (3750, Fever),
        (3999, Fever),
        (4000, Hyperpyrexia),
        (i16::MAX, Hyperpyrexia),
    ];
    for (c, class) in cases {
        assert_eq!(classify_temp(c), class, "{c} centi-°C should be {class:?}");
    }
}

#[test]
fn messages_are_described_for_the_display() {
    let d = |m: Message| describe(&m);
    assert_eq!(d(Message::Ping), "ping");
    assert_eq!(d(Message::Temperature { sensor: 1, centi_c: 3712 }), "sensor 1: 37.12 °C (Normal)");
    assert_eq!(d(Message::Temperature { sensor: 4, centi_c: 3905 }), "sensor 4: 39.05 °C (Fever)");
    assert_eq!(d(Message::HeartRate(48)), "bradycardia: 48 bpm", "below 60");
    assert_eq!(d(Message::HeartRate(60)), "normal: 60 bpm", "60..=100 is normal");
    assert_eq!(d(Message::HeartRate(100)), "normal: 100 bpm");
    assert_eq!(d(Message::HeartRate(101)), "tachycardia: 101 bpm", "above 100");
    assert_eq!(d(Message::Accel { x: 0, y: 0, z: 0 }), "free fall", "0 g on every axis");
    assert_eq!(d(Message::Accel { x: 2500, y: 10, z: 15000 }), "tilted: x = 2500, y = 10", "|x| > 2000");
    assert_eq!(d(Message::Accel { x: 5, y: -2001, z: 15000 }), "tilted: x = 5, y = -2001", "|y| > 2000");
    assert_eq!(d(Message::Accel { x: 0, y: 0, z: 16384 }), "level: z = 16384", "x = y = 0 but z ≠ 0 is level, not free fall");
    assert_eq!(d(Message::Accel { x: -2000, y: 2000, z: 16000 }), "level: z = 16000", "exactly ±2000 is still level");
}
