// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    // ✓ when the answer matches the task, otherwise what it should have been
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: the checksum is a wrapping sum: it rolls over past 0xFF like a u8 counter
    let sum = checksum(&[0x03, 0x01, 0x01, 0x0E, 0x80]); // len, kind, payload of "sensor 1: 37.12 °C"
    println!("1. checksum([03 01 01 0E 80]) = 0x{sum:02X}  {}", mark(sum == 0x93, "0x93"));
    let wrapped = checksum(&[0xFF, 0x02]);
    println!("   checksum([FF 02]) = 0x{wrapped:02X}  {}", mark(wrapped == 0x01, "0x01 (wraps around)"));

    // 2: one frame at a time, the good one and every kind of broken one
    let temp_frame = [0xAA, 0x03, 0x01, 0x01, 0x0E, 0x80, 0x93];
    let cases: [(&str, &[u8], Result<Message, DecodeError>); 7] = [
        ("temperature frame", &temp_frame, Ok(Message::Temperature { sensor: 1, centi_c: 3712 })),
        ("empty", &[], Err(DecodeError::TooShort)),
        ("wrong sync byte", &[0x55, 0x00, 0x00, 0x00], Err(DecodeError::BadSync(0x55))),
        ("len says 2, has 1", &[0xAA, 0x02, 0x02, 72, 0x4C], Err(DecodeError::BadLength { declared: 2, actual: 1 })),
        ("bad checksum", &[0xAA, 0x01, 0x02, 72, 0x00], Err(DecodeError::BadChecksum { computed: 0x4B, received: 0x00 })),
        ("heart rate 10 bpm", &[0xAA, 0x01, 0x02, 10, 0x0D], Err(DecodeError::OutOfRange(10))),
        ("unknown kind 7", &[0xAA, 0x00, 0x07, 0x07], Err(DecodeError::UnknownKind(7))),
    ];
    for (what, frame, want) in cases {
        let got = decode(frame);
        println!("2. {:<26} → {:<45} {}", format!("decode({what})"), format!("{got:?}"), mark(got == want, &format!("{want:?}")));
    }

    // 3: a raw UART stream: 2 garbage bytes, a ping, heart rate 48, a tilted accel frame, then a cut-off frame
    let accel = [0x06, 0x03, 0x09, 0xC4, 0x00, 0x0A, 0x40, 0x00]; // x = 2500, y = 10, z = 16384
    let mut stream = vec![0x13, 0x37, 0xAA, 0x00, 0x00, 0x00, 0xAA, 0x01, 0x02, 48, 0x33, 0xAA];
    stream.extend_from_slice(&accel);
    stream.push(0x20); // the accel frame's checksum
    stream.extend_from_slice(&[0xAA, 0x03, 0x01]); // incomplete: ignored
    let results = decode_stream(&stream);
    let want = [Ok(Message::Ping), Ok(Message::HeartRate(48)), Ok(Message::Accel { x: 2500, y: 10, z: 16384 })];
    println!("3. decode_stream({} bytes) → {} frames  {}", stream.len(), results.len(), mark(results == want, "3 frames: Ping, HeartRate(48), Accel"));
    for r in &results {
        println!("     {r:?}");
    }

    // 4: range patterns on body temperature, in hundredths of a degree
    for (c, want) in [(3420, TempClass::Hypothermia), (3500, TempClass::Normal), (3749, TempClass::Normal), (3750, TempClass::Fever), (4105, TempClass::Hyperpyrexia)] {
        let got = classify_temp(c);
        println!("4. classify_temp({c}) = {:<12} ({:.2} °C)  {}", format!("{got:?}"), c as f32 / 100.0, mark(got == want, &format!("{want:?}")));
    }

    // 5: what the wearable's little display would show
    let show = [
        (Message::Ping, "ping"),
        (Message::Temperature { sensor: 1, centi_c: 3712 }, "sensor 1: 37.12 °C (Normal)"),
        (Message::HeartRate(48), "bradycardia: 48 bpm"),
        (Message::HeartRate(72), "normal: 72 bpm"),
        (Message::HeartRate(130), "tachycardia: 130 bpm"),
        (Message::Accel { x: 0, y: 0, z: 0 }, "free fall"),
        (Message::Accel { x: 2500, y: 10, z: 16384 }, "tilted: x = 2500, y = 10"),
        (Message::Accel { x: 30, y: -12, z: 16384 }, "level: z = 16384"),
    ];
    for (msg, want) in show {
        let got = describe(&msg);
        println!("5. describe → {got:<28} {}", mark(got == want, want));
    }
}
