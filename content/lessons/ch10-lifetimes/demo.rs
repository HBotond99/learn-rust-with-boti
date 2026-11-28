// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // Two frames: [SYNC][len][payload][checksum = payload sum]
    let a_bytes = [SYNC, 3, 1, 2, 3, 6];
    let b_bytes = [SYNC, 2, 0x10, 0x20, 0x30];

    // 1: parse; the payload must be a view INTO a_bytes, not a copy (same address)
    let a = parse_frame(&a_bytes).expect("parse_frame should accept this valid frame");
    let ok = a.header == [SYNC, 3] && a.payload == [1, 2, 3] && a.checksum == 6;
    println!("1. parse_frame([SYNC, 3, 1, 2, 3, 6]) → {a:?}  {}", mark(ok, "header [170, 3] (0xAA = 170), payload [1, 2, 3], checksum 6"));
    let borrowed = std::ptr::eq(a.payload.as_ptr(), a_bytes[2..].as_ptr());
    println!("   payload points into the receive buffer (zero-copy)  {}", mark(borrowed, "a slice of the input, e.g. &buf[2..2 + len]"));
    let broken: [(&[u8], ParseError); 4] = [
        (&[SYNC], ParseError::TooShort),
        (&[0x55, 1, 9, 9], ParseError::BadSync),
        (&[SYNC, 4, 1, 2], ParseError::Truncated),
        (&[SYNC, 2, 1, 2, 99], ParseError::BadChecksum),
    ];
    for (bytes, want) in broken {
        let r = parse_frame(bytes);
        println!("   parse_frame({bytes:?}) → {r:?}  {}", mark(r == Err(want), &format!("Err({want:?})")));
    }

    // 2: bytes on the wire
    let b = parse_frame(&b_bytes).expect("parse_frame should accept this valid frame");
    println!("2. wire_len → a: {}, b: {}  {}", a.wire_len(), b.wire_len(), mark((a.wire_len(), b.wire_len()) == (6, 5), "6, 5"));

    // 3: a message for each error (they must all be different)
    let texts: Vec<&'static str> = broken.iter().map(|(_, e)| e.describe()).collect();
    for (i, ((_, e), t)) in broken.iter().zip(&texts).enumerate() {
        println!("{}{e:?}.describe() → \"{t}\"", if i == 0 { "3. " } else { "   " });
    }
    let all_different = texts.iter().enumerate().all(|(i, t)| !t.is_empty() && !texts[..i].contains(t));
    println!("   four different, non-empty messages  {}", mark(all_different, "a different message for each variant"));

    // 4: the longer payload, still borrowed from its own buffer
    let longer = longer_payload(&a, &b);
    println!("4. longer_payload(a, b) → {longer:?}  {}", mark(longer == [1, 2, 3], "[1, 2, 3]"));
    let b2_bytes = [SYNC, 2, 1, 1, 2];
    let b2 = parse_frame(&b2_bytes).expect("parse_frame should accept this valid frame");
    let tie = longer_payload(&b, &b2);
    println!("   tie: longer_payload(b, [1, 1]) → {tie:?}  {}", mark(tie == [0x10, 0x20], "[16, 32] (the first one)"));

    // 5: a receive buffer with garbage before and between the frames
    let rx = [0x00, 0xFF, SYNC, 1, 7, 7, 0x13, SYNC, 2, 5, 5, 10];
    let mut reader = FrameReader::new(&rx);
    let mut payloads = Vec::new();
    while let Some(frame) = reader.next_frame() {
        payloads.push(frame.payload);
    }
    println!("5. FrameReader → payloads {payloads:?}, skipped {} garbage bytes  {}", reader.skipped(), mark(payloads == [&[7][..], &[5, 5][..]] && reader.skipped() == 3, "[[7], [5, 5]], skipped 3 (0x00, 0xFF, 0x13)"));

    // 6: ECG samples: 0 = lead off, 4095 = amplifier saturated
    let ecg = [512, 530, 0, 0, 600, 640, 700, 650, 4095, 520];
    let run = longest_valid_run(&ecg, 4095);
    println!("6. longest_valid_run(ECG) → {run:?}  {}", mark(run == [600, 640, 700, 650], "[600, 640, 700, 650]"));
    let tie = longest_valid_run(&[5, 0, 6], 10);
    println!("   tie [5, 0, 6] → {tie:?}  {}", mark(tie == [5], "[5] (the first run)"));
    let none = longest_valid_run(&[0, 4095, 0], 4095);
    println!("   no valid samples → {none:?}  {}", mark(none.is_empty(), "[]"));
}
