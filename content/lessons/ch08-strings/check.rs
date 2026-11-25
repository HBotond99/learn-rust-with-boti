use task::*;

fn reading(name: &str, value: f32, unit: &str) -> Reading {
    Reading { name: name.to_string(), value, unit: unit.to_string() }
}

#[test]
fn checksum_is_xor_of_bytes() {
    assert_eq!(nmea_checksum(""), 0, "empty body → 0");
    assert_eq!(nmea_checksum("A"), 0x41, "a single byte is its own checksum");
    assert_eq!(nmea_checksum("AA"), 0, "x ^ x = 0");
    assert_eq!(nmea_checksum("TEMP,23.5,C"), 0x55);
}

#[test]
fn checksum_covers_utf8_bytes_not_chars() {
    assert_eq!(
        nmea_checksum("TEMP,23.5,°C"),
        0x27,
        "'°' is two bytes (0xC2 0xB0) and both go into the XOR — loop over bytes(), not chars()"
    );
}

#[test]
fn format_line_builds_a_valid_frame() {
    assert_eq!(format_line("TEMP", 23.46, "C"), "$TEMP,23.5,C*55\r\n", "value with 1 decimal, uppercase hex, CRLF");
    assert_eq!(format_line("TEMP", 23.46, "°C"), "$TEMP,23.5,°C*27\r\n", "non-ASCII unit must still give the right checksum");
    assert_eq!(format_line("SPO2", 97.0, "%"), "$SPO2,97.0,%*4B\r\n", "97.0 keeps its decimal");
    assert_eq!(format_line("TEMP", -4.2, "°C"), "$TEMP,-4.2,°C*38\r\n", "negative values");
}

#[test]
fn parse_line_accepts_valid_lines() {
    assert_eq!(parse_line("$TEMP,23.5,C*55"), Some(reading("TEMP", 23.5, "C")), "plain line without line ending");
    assert_eq!(parse_line("$TEMP,23.5,°C*27\r\n"), Some(reading("TEMP", 23.5, "°C")), "trailing \\r\\n must be ignored");
    assert_eq!(parse_line("$HR,72.0,bpm*7e"), Some(reading("HR", 72.0, "bpm")), "lowercase hex checksum is fine too");
}

#[test]
fn parse_line_rejects_corrupt_lines() {
    assert_eq!(parse_line("TEMP,23.5,C*55"), None, "missing '$'");
    assert_eq!(parse_line("$TEMP,23.5,C"), None, "missing '*' and checksum");
    assert_eq!(parse_line("$TEMP,23.5,C*56"), None, "wrong checksum");
    assert_eq!(parse_line("$TEMP,24.5,C*55"), None, "one flipped digit in the body → checksum mismatch");
    assert_eq!(parse_line("$TEMP,23.5,C*5"), None, "checksum must be exactly 2 hex digits");
    assert_eq!(parse_line("$TEMP,23.5,C*ZZ"), None, "checksum must be hex");
    assert_eq!(parse_line(""), None, "empty line");
}

#[test]
fn parse_line_rejects_bad_fields_with_valid_checksum() {
    // build lines with a correct checksum so only the field checks can reject them
    let framed = |body: &str| format!("${body}*{:02X}", nmea_checksum(body));
    assert_eq!(parse_line(&framed("TEMP,23.5")), None, "only 2 fields");
    assert_eq!(parse_line(&framed("TEMP,23.5,C,extra")), None, "4 fields");
    assert_eq!(parse_line(&framed(",23.5,C")), None, "empty name");
    assert_eq!(parse_line(&framed("TEMP,warm,C")), None, "value is not a number");
}

#[test]
fn format_then_parse_round_trips() {
    for (name, value, unit) in [("TEMP", 36.6, "°C"), ("ECG", -0.4, "mV"), ("EMG", 12.0, "µV"), ("PRESS", 101.3, "kPa")] {
        let line = format_line(name, value, unit);
        let parsed = parse_line(&line);
        assert_eq!(parsed, Some(reading(name, value, unit)), "parse_line(format_line(..)) must give back the reading, line was {line:?}");
    }
}

#[test]
fn unit_lengths_counts_bytes_and_chars() {
    assert_eq!(unit_lengths("C"), (1, 1));
    assert_eq!(unit_lengths("°C"), (3, 2), "'°' is 2 bytes in UTF-8");
    assert_eq!(unit_lengths("µV"), (3, 2), "'µ' is 2 bytes too");
    assert_eq!(unit_lengths("mmHg"), (4, 4));
    assert_eq!(unit_lengths(""), (0, 0));
}

#[test]
fn fit_display_never_splits_a_character() {
    let msg = "Temp 23.5 °C"; // 13 bytes, '°' at bytes 10..12
    assert_eq!(fit_display(msg, 20), msg, "already fits → unchanged");
    assert_eq!(fit_display(msg, 13), msg, "exactly fits → unchanged");
    assert_eq!(fit_display(msg, 12), "Temp 23.5 °", "cut after '°'");
    assert_eq!(fit_display(msg, 11), "Temp 23.5 ", "byte 11 is inside '°' → back off to byte 10");
    assert_eq!(fit_display(msg, 4), "Temp");
    assert_eq!(fit_display(msg, 0), "", "zero budget → empty string");
    assert_eq!(fit_display("°°°", 5), "°°", "each '°' is 2 bytes: 5 bytes fit two of them");
}
