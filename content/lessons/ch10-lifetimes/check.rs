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

/// true if `part` lies inside `whole` (same memory, no copy)
fn inside(part: &[u8], whole: &[u8]) -> bool {
    let (p, w) = (part.as_ptr() as usize, whole.as_ptr() as usize);
    p >= w && p + part.len() <= w + whole.len()
}

#[test]
fn valid_frame_is_parsed_without_copying() {
    let buf = [0xAA, 0x03, 0x10, 0x20, 0x30, 0x60, 0xFF, 0xFF];
    let f = parse_frame(&buf).expect("a valid frame followed by extra bytes must parse");
    assert_eq!(f.header, &[0xAA, 0x03], "header = sync + len");
    assert_eq!(f.payload, &[0x10, 0x20, 0x30]);
    assert_eq!(f.checksum, 0x60, "0x10 + 0x20 + 0x30 = 0x60");
    assert_eq!(f.payload.as_ptr(), buf[2..].as_ptr(), "payload must point into the buffer (zero-copy), not into a copy");
    assert_eq!(f.header.as_ptr(), buf.as_ptr(), "header must point at buf[0]");
    assert_eq!(f.wire_len(), 6, "2 header + 3 payload + 1 checksum");
}

#[test]
fn empty_payload_and_wrapping_checksum() {
    let f = parse_frame(&[0xAA, 0x00, 0x00]).expect("empty payload, checksum 0");
    assert!(f.payload.is_empty());
    assert_eq!(f.wire_len(), 3);
    let g = parse_frame(&[0xAA, 0x02, 0xFF, 0x02, 0x01]).expect("0xFF + 0x02 wraps to 0x01");
    assert_eq!(g.payload, &[0xFF, 0x02]);
}

#[test]
fn errors_are_reported_in_order() {
    assert_eq!(parse_frame(&[]), Err(ParseError::TooShort), "empty buffer");
    assert_eq!(parse_frame(&[0xAA]), Err(ParseError::TooShort), "sync but no length byte");
    assert_eq!(parse_frame(&[0x55]), Err(ParseError::TooShort), "length is checked before sync");
    assert_eq!(parse_frame(&[0x55, 0x00, 0x00]), Err(ParseError::BadSync));
    assert_eq!(parse_frame(&[0xAA, 0x05, 0x01, 0x02]), Err(ParseError::Truncated), "len 5 but only 2 payload bytes");
    assert_eq!(parse_frame(&[0xAA, 0x02, 0x01, 0x02]), Err(ParseError::Truncated), "checksum byte missing");
    assert_eq!(parse_frame(&[0xAA, 0x02, 0x01, 0x02, 0x04]), Err(ParseError::BadChecksum), "1 + 2 = 3, not 4");
}

#[test]
fn error_descriptions_are_static_and_distinct() {
    let all = [ParseError::TooShort, ParseError::BadSync, ParseError::Truncated, ParseError::BadChecksum];
    let msgs: Vec<&'static str> = all.iter().map(|e| e.describe()).collect();
    for (e, m) in all.iter().zip(&msgs) {
        assert!(!m.trim().is_empty(), "{e:?} needs a message");
    }
    for i in 0..msgs.len() {
        for j in i + 1..msgs.len() {
            assert_ne!(msgs[i], msgs[j], "{:?} and {:?} need different messages", all[i], all[j]);
        }
    }
}

#[test]
fn longer_payload_borrows_from_the_buffer() {
    let buf = [0xAA, 0x01, 0x07, 0x07, 0xAA, 0x02, 0x01, 0x01, 0x02, 0xAA, 0x02, 0x03, 0x03, 0x06];
    let a = parse_frame(&buf[0..]).unwrap();
    let b = parse_frame(&buf[4..]).unwrap();
    let c = parse_frame(&buf[9..]).unwrap();
    let long = longer_payload(&a, &b);
    assert_eq!(long, &[0x01, 0x01], "b has the longer payload");
    assert_eq!(long.as_ptr(), buf[6..].as_ptr(), "must return b's slice itself, not a copy");
    let tie = longer_payload(&b, &c);
    assert_eq!(tie.as_ptr(), b.payload.as_ptr(), "on a tie, return the first frame's payload");
}

#[test]
fn reader_resynchronizes_and_frames_outlive_it() {
    let rx: Vec<u8> = vec![
        0x00, 0x13, // line noise
        0xAA, 0x02, 0x01, 0x02, 0x03, // frame A
        0xAA, 0x01, 0x07, 0x00, // corrupted frame (bad checksum)
        0xAA, 0x03, 0x0A, 0x0B, 0x0C, 0x21, // frame B
        0xAA, 0x05, 0x01, // truncated tail
    ];
    let (frames, skipped) = {
        let mut reader = FrameReader::new(&rx);
        let mut v = Vec::new();
        while let Some(f) = reader.next_frame() {
            v.push(f);
        }
        assert_eq!(reader.next_frame(), None, "an exhausted reader keeps returning None");
        (v, reader.skipped())
    }; // the reader is gone here; the frames must still be usable (they borrow rx, not the reader)
    assert_eq!(frames.len(), 2, "two valid frames in the stream");
    assert_eq!(frames[0].payload, &[0x01, 0x02]);
    assert_eq!(frames[1].payload, &[0x0A, 0x0B, 0x0C]);
    for f in &frames {
        assert!(inside(f.payload, &rx), "every payload must point into the receive buffer");
    }
    assert_eq!(skipped, 9, "2 noise bytes + 4 bytes of the corrupted frame + 3 bytes of the truncated tail");
}

#[test]
fn reader_on_empty_buffer() {
    let empty: [u8; 0] = [];
    let mut r = FrameReader::new(&empty);
    assert_eq!(r.next_frame(), None);
    assert_eq!(r.skipped(), 0);
    let one = [0xAA, 0x00, 0x00];
    let mut r = FrameReader::new(&one);
    assert!(r.next_frame().is_some(), "a buffer holding exactly one frame");
    assert_eq!(r.next_frame(), None);
    assert_eq!(r.skipped(), 0, "nothing was garbage");
}

#[test]
fn longest_valid_run_in_an_ecg_trace() {
    // 12-bit ECG: leads off (0) at 100..140, amplifier saturated (4095) at 380..400
    let mut ecg = [0u16; 600];
    for (i, s) in ecg.iter_mut().enumerate() {
        let phase = (i % 150) as f32;
        let qrs = 900.0 * (-((phase - 40.0) * (phase - 40.0)) / 8.0).exp();
        let t_wave = 200.0 * (-((phase - 90.0) * (phase - 90.0)) / 200.0).exp();
        *s = (2048.0 + qrs + t_wave) as u16;
    }
    for s in &mut ecg[100..140] {
        *s = 0;
    }
    for s in &mut ecg[380..400] {
        *s = 4095;
    }
    let run = longest_valid_run(&ecg, 4095);
    let start = (run.as_ptr() as usize - ecg.as_ptr() as usize) / 2;
    let mask: Vec<f32> = (0..600).map(|i| if i >= start && i < start + run.len() { 4095.0 } else { 0.0 }).collect();
    let data: Vec<f32> = ecg.iter().map(|&s| s as f32).collect();
    viz(
        "1_ecg",
        format!(
            r#"{{"kind":"plot","title":"ECG with leads-off and saturation: your longest valid run = samples {start}..{}","xLabel":"sample","yLabel":"ADC counts","series":[{{"name":"ECG","data":[{}]}},{{"name":"longest valid run","data":[{}],"step":true}}]}}"#,
            start + run.len(),
            join(&data),
            join(&mask)
        ),
    );
    assert_eq!(run.len(), 240, "the longest clean stretch is 140..380");
    assert_eq!(run.as_ptr(), ecg[140..].as_ptr(), "the run must be a slice of the input starting at sample 140");
}

#[test]
fn longest_valid_run_edge_cases() {
    let tie = [5u16, 5, 0, 6, 6];
    assert_eq!(longest_valid_run(&tie, 100).as_ptr(), tie.as_ptr(), "on a tie, return the first run");
    assert!(longest_valid_run(&[0, 4095, 5000, 0], 4095).is_empty(), "no valid samples → empty slice");
    assert!(longest_valid_run(&[], 4095).is_empty(), "empty input → empty slice");
    let edge = [4094u16, 4094, 4095, 1];
    assert_eq!(longest_valid_run(&edge, 4095), &[4094, 4094], "4094 is valid, 4095 (full scale) is not");
    let all = [1u16, 2, 3];
    assert_eq!(longest_valid_run(&all, 4095).len(), 3, "a fully valid trace is one run to the very end");
}
