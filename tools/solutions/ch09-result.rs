use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BusError {
    Nack,
    Timeout,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SensorError {
    Nack,
    Timeout,
    CrcMismatch { expected: u8, got: u8 },
    OutOfRange(f32),
    BadConfig,
}

pub struct MockBus {
    script: Vec<Result<[u8; 3], BusError>>,
    pub reads: usize,
}

impl MockBus {
    pub fn new(script: Vec<Result<[u8; 3], BusError>>) -> MockBus {
        MockBus { script, reads: 0 }
    }

    pub fn read(&mut self) -> Result<[u8; 3], BusError> {
        let r = self.script.get(self.reads).copied().unwrap_or(Err(BusError::Timeout));
        self.reads += 1;
        r
    }
}

pub fn crc8(data: &[u8]) -> u8 {
    let mut crc: u8 = 0xFF;
    for &byte in data {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { (crc << 1) ^ 0x31 } else { crc << 1 };
        }
    }
    crc
}

impl From<BusError> for SensorError {
    fn from(e: BusError) -> SensorError {
        match e {
            BusError::Nack => SensorError::Nack,
            BusError::Timeout => SensorError::Timeout,
        }
    }
}

impl fmt::Display for SensorError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SensorError::Nack => write!(f, "sensor did not acknowledge (NACK)"),
            SensorError::Timeout => write!(f, "sensor timed out"),
            SensorError::CrcMismatch { expected, got } => {
                write!(f, "CRC mismatch: expected 0x{expected:02X}, got 0x{got:02X}")
            }
            SensorError::OutOfRange(t) => write!(f, "temperature {t:.1} °C out of range"),
            SensorError::BadConfig => write!(f, "invalid alarm limit in config"),
        }
    }
}

impl SensorError {
    pub fn is_transient(&self) -> bool {
        matches!(self, SensorError::Nack | SensorError::Timeout | SensorError::CrcMismatch { .. })
    }
}

pub fn decode(frame: [u8; 3]) -> Result<f32, SensorError> {
    let expected = crc8(&frame[..2]);
    if expected != frame[2] {
        return Err(SensorError::CrcMismatch { expected, got: frame[2] });
    }
    let raw = u16::from_be_bytes([frame[0], frame[1]]);
    let t = -45.0 + 175.0 * raw as f32 / 65535.0;
    if !(-40.0..=125.0).contains(&t) {
        return Err(SensorError::OutOfRange(t));
    }
    Ok(t)
}

pub fn read_temperature(bus: &mut MockBus) -> Result<f32, SensorError> {
    let frame = bus.read()?;
    decode(frame)
}

pub fn read_with_retry(bus: &mut MockBus, max_attempts: u32) -> Result<f32, SensorError> {
    let mut last = SensorError::Timeout;
    for _ in 0..max_attempts.max(1) {
        match read_temperature(bus) {
            Ok(t) => return Ok(t),
            Err(e) if e.is_transient() => last = e,
            Err(e) => return Err(e),
        }
    }
    Err(last)
}

pub fn parse_alarm_limit(text: &str) -> Result<f32, SensorError> {
    let t: f32 = text.trim().parse().map_err(|_| SensorError::BadConfig)?;
    if !(-40.0..=125.0).contains(&t) {
        return Err(SensorError::OutOfRange(t));
    }
    Ok(t)
}
