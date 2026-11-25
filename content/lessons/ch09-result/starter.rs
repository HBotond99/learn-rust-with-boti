//! Chapter 9.2 — Result and the ? operator
//! Press Ctrl+Enter to compile and run the tests.

use std::fmt;

/// Low-level bus failure, as an I²C HAL would report it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BusError {
    Nack,
    Timeout,
}

/// Everything that can go wrong when reading the temperature sensor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SensorError {
    Nack,
    Timeout,
    CrcMismatch { expected: u8, got: u8 },
    OutOfRange(f32),
    BadConfig,
}

/// A scripted fake I²C bus: each `read()` returns the next scripted response.
/// When the script runs out, it keeps returning `Err(BusError::Timeout)`.
pub struct MockBus {
    script: Vec<Result<[u8; 3], BusError>>,
    pub reads: usize,
}

impl MockBus {
    pub fn new(script: Vec<Result<[u8; 3], BusError>>) -> MockBus {
        MockBus { script, reads: 0 }
    }

    /// Read one 3-byte frame: [MSB, LSB, CRC].
    pub fn read(&mut self) -> Result<[u8; 3], BusError> {
        let r = self.script.get(self.reads).copied().unwrap_or(Err(BusError::Timeout));
        self.reads += 1;
        r
    }
}

/// Sensirion-style CRC-8 (polynomial 0x31, init 0xFF). Provided, already correct.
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

/// TODO 1: map each BusError to the SensorError with the same name
impl From<BusError> for SensorError {
    fn from(e: BusError) -> SensorError {
        todo!()
    }
}

/// TODO 2: human-readable messages (see task)
impl fmt::Display for SensorError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

impl SensorError {
    /// TODO 3: true for faults worth retrying (Nack, Timeout, CrcMismatch)
    pub fn is_transient(&self) -> bool {
        todo!()
    }
}

/// TODO 4: frame -> CRC check -> convert -> range check
pub fn decode(frame: [u8; 3]) -> Result<f32, SensorError> {
    todo!()
}

/// TODO 5: one bus read + decode, using `?`
pub fn read_temperature(bus: &mut MockBus) -> Result<f32, SensorError> {
    todo!()
}

/// TODO 6: retry transient faults, up to max_attempts reads in total (at least 1)
pub fn read_with_retry(bus: &mut MockBus, max_attempts: u32) -> Result<f32, SensorError> {
    todo!()
}

/// TODO 7: parse an alarm limit from a config string with map_err
pub fn parse_alarm_limit(text: &str) -> Result<f32, SensorError> {
    todo!()
}
