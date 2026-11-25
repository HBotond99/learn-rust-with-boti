//! Chapter 11 — Writing automated tests: a mock I²C bus
//! Press Ctrl+Enter to compile and run the tests.

use std::collections::VecDeque;

/// An I²C bus, like `embedded_hal::i2c::I2c` (simplified)
pub trait I2c {
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), I2cError>;
    fn write_read(&mut self, addr: u8, bytes: &[u8], buffer: &mut [u8]) -> Result<(), I2cError>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum I2cError {
    /// the device did not acknowledge
    Nack,
    /// (mock only) the test did not queue an answer
    NoResponseQueued,
}

pub const TMP102_ADDR: u8 = 0x48;

/// A recording, scriptable I²C bus for host tests. You may change the fields.
pub struct MockI2c {
    writes: Vec<(u8, Vec<u8>)>,
    reads: VecDeque<Vec<u8>>,
    nack_next: bool,
}

impl MockI2c {
    /// TODO 1a
    pub fn new() -> Self {
        todo!()
    }

    /// TODO 1b: queue an answer for a later write_read (FIFO)
    pub fn queue_read(&mut self, bytes: &[u8]) {
        todo!()
    }

    /// TODO 1c: the next transaction returns Err(Nack)
    pub fn fail_next(&mut self) {
        todo!()
    }

    /// TODO 1d: all writes so far (address, bytes)
    pub fn writes(&self) -> &[(u8, Vec<u8>)] {
        todo!()
    }

    /// TODO 1e
    pub fn pending_reads(&self) -> usize {
        todo!()
    }
}

/// TODO 1f: record writes, replay queued reads, panic on a length mismatch
impl I2c for MockI2c {
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), I2cError> {
        todo!()
    }

    fn write_read(&mut self, addr: u8, bytes: &[u8], buffer: &mut [u8]) -> Result<(), I2cError> {
        todo!()
    }
}

/// TODO 2a: pointer [0x00], read 2 bytes, signed 12-bit × 0.0625 °C
pub fn read_temperature_c(i2c: &mut impl I2c) -> Result<f32, I2cError> {
    todo!()
}

/// TODO 2b: write [0x01, 0x61, 0xA0] to 0x48
pub fn enter_shutdown(i2c: &mut impl I2c) -> Result<(), I2cError> {
    todo!()
}

/// TODO 3: Ok if |actual - expected| <= tol, else Err naming both values (NaN -> Err)
pub fn assert_close(actual: f32, expected: f32, tol: f32) -> Result<(), String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TODO 4a: remove #[ignore]; queue [0xE7, 0x00] and check that you get -25.0 °C
    #[test]
    #[ignore]
    fn decodes_negative_temperature() -> Result<(), String> {
        todo!()
    }

    /// TODO 4b: remove #[ignore]; check that a NACK during enter_shutdown is returned as Err(Nack)
    #[test]
    #[ignore]
    fn shutdown_reports_nack() {
        todo!()
    }
}
