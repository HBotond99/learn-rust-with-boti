//! Chapter 8.2 — Strings & UTF-8 on the wire
//! Press Ctrl+Enter to compile and run the tests.

/// One decoded telemetry line, e.g. `$TEMP,23.5,°C*27`.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub name: String,
    pub value: f32,
    pub unit: String,
}

/// TODO 1: XOR of all bytes of the body (between '$' and '*')
pub fn nmea_checksum(body: &str) -> u8 {
    todo!()
}

/// TODO 2: "$NAME,value(1 decimal),unit*HH\r\n"
pub fn format_line(name: &str, value: f32, unit: &str) -> String {
    todo!()
}

/// TODO 3: parse and validate a line; None if anything is wrong
pub fn parse_line(line: &str) -> Option<Reading> {
    todo!()
}

/// TODO 4: (number of bytes, number of chars)
pub fn unit_lengths(unit: &str) -> (usize, usize) {
    todo!()
}

/// TODO 5: longest prefix of at most max_bytes bytes that ends on a char boundary
pub fn fit_display(text: &str, max_bytes: usize) -> &str {
    todo!()
}
