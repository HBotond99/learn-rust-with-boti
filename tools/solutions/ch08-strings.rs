#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub name: String,
    pub value: f32,
    pub unit: String,
}

pub fn nmea_checksum(body: &str) -> u8 {
    let mut cs = 0u8;
    for b in body.bytes() {
        cs ^= b;
    }
    cs
}

pub fn format_line(name: &str, value: f32, unit: &str) -> String {
    let body = format!("{name},{value:.1},{unit}");
    format!("${body}*{:02X}\r\n", nmea_checksum(&body))
}

pub fn parse_line(line: &str) -> Option<Reading> {
    let rest = line.trim_end().strip_prefix('$')?;
    let (body, hex) = rest.split_once('*')?;
    if hex.len() != 2 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let cs = u8::from_str_radix(hex, 16).ok()?;
    if cs != nmea_checksum(body) {
        return None;
    }
    let fields: Vec<&str> = body.split(',').collect();
    if fields.len() != 3 || fields[0].is_empty() {
        return None;
    }
    let value: f32 = fields[1].parse().ok()?;
    Some(Reading {
        name: fields[0].to_string(),
        value,
        unit: fields[2].to_string(),
    })
}

pub fn unit_lengths(unit: &str) -> (usize, usize) {
    (unit.len(), unit.chars().count())
}

pub fn fit_display(text: &str, max_bytes: usize) -> &str {
    let mut end = max_bytes.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
