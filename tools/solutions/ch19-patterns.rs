#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    Ping,
    Temperature { sensor: u8, centi_c: i16 },
    HeartRate(u8),
    Accel { x: i16, y: i16, z: i16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    TooShort,
    BadSync(u8),
    BadLength { declared: u8, actual: usize },
    BadChecksum { computed: u8, received: u8 },
    UnknownKind(u8),
    PayloadSize { kind: u8, len: usize },
    OutOfRange(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempClass {
    Hypothermia,
    Normal,
    Fever,
    Hyperpyrexia,
}

pub fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

pub fn decode(frame: &[u8]) -> Result<Message, DecodeError> {
    let (len, kind, body, sum) = match frame {
        [] => return Err(DecodeError::TooShort),
        [sync, ..] if *sync != 0xAA => return Err(DecodeError::BadSync(*sync)),
        [0xAA, len, kind, body @ .., sum] => (*len, *kind, body, *sum),
        _ => return Err(DecodeError::TooShort),
    };
    if body.len() != len as usize {
        return Err(DecodeError::BadLength { declared: len, actual: body.len() });
    }
    let computed = checksum(&frame[1..frame.len() - 1]);
    if computed != sum {
        return Err(DecodeError::BadChecksum { computed, received: sum });
    }
    match (kind, body) {
        (0x00, []) => Ok(Message::Ping),
        (0x01, &[sensor, hi, lo]) => Ok(Message::Temperature { sensor, centi_c: i16::from_be_bytes([hi, lo]) }),
        (0x02, &[bpm @ 20..=250]) => Ok(Message::HeartRate(bpm)),
        (0x02, &[bpm]) => Err(DecodeError::OutOfRange(bpm)),
        (0x03, &[xh, xl, yh, yl, zh, zl]) => Ok(Message::Accel {
            x: i16::from_be_bytes([xh, xl]),
            y: i16::from_be_bytes([yh, yl]),
            z: i16::from_be_bytes([zh, zl]),
        }),
        (kind @ 0x00..=0x03, body) => Err(DecodeError::PayloadSize { kind, len: body.len() }),
        (kind, _) => Err(DecodeError::UnknownKind(kind)),
    }
}

pub fn decode_stream(bytes: &[u8]) -> Vec<Result<Message, DecodeError>> {
    let mut out = Vec::new();
    let mut rest = bytes;
    while let [first, tail @ ..] = rest {
        if *first != 0xAA {
            rest = tail;
            continue;
        }
        let Some(&len) = tail.first() else { break };
        let n = len as usize + 4;
        if rest.len() < n {
            break;
        }
        out.push(decode(&rest[..n]));
        rest = &rest[n..];
    }
    out
}

pub fn classify_temp(centi_c: i16) -> TempClass {
    match centi_c {
        ..3500 => TempClass::Hypothermia,
        3500..3750 => TempClass::Normal,
        3750..4000 => TempClass::Fever,
        4000.. => TempClass::Hyperpyrexia,
    }
}

pub fn describe(msg: &Message) -> String {
    match *msg {
        Message::Ping => "ping".to_string(),
        Message::Temperature { sensor, centi_c } => {
            format!("sensor {sensor}: {:.2} °C ({:?})", centi_c as f32 / 100.0, classify_temp(centi_c))
        }
        Message::HeartRate(bpm @ ..60) => format!("bradycardia: {bpm} bpm"),
        Message::HeartRate(bpm @ 60..=100) => format!("normal: {bpm} bpm"),
        Message::HeartRate(bpm) => format!("tachycardia: {bpm} bpm"),
        Message::Accel { x: 0, y: 0, z: 0 } => "free fall".to_string(),
        Message::Accel { x, y, .. } if x.unsigned_abs() > 2000 || y.unsigned_abs() > 2000 => {
            format!("tilted: x = {x}, y = {y}")
        }
        Message::Accel { z, .. } => format!("level: z = {z}"),
    }
}
