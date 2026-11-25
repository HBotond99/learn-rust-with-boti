use std::collections::VecDeque;

pub trait I2c {
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), I2cError>;
    fn write_read(&mut self, addr: u8, bytes: &[u8], buffer: &mut [u8]) -> Result<(), I2cError>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum I2cError {
    Nack,
    NoResponseQueued,
}

pub const TMP102_ADDR: u8 = 0x48;

pub struct MockI2c {
    writes: Vec<(u8, Vec<u8>)>,
    reads: VecDeque<Vec<u8>>,
    nack_next: bool,
}

impl MockI2c {
    pub fn new() -> Self {
        MockI2c { writes: Vec::new(), reads: VecDeque::new(), nack_next: false }
    }

    pub fn queue_read(&mut self, bytes: &[u8]) {
        self.reads.push_back(bytes.to_vec());
    }

    pub fn fail_next(&mut self) {
        self.nack_next = true;
    }

    pub fn writes(&self) -> &[(u8, Vec<u8>)] {
        &self.writes
    }

    pub fn pending_reads(&self) -> usize {
        self.reads.len()
    }

    fn take_nack(&mut self) -> Result<(), I2cError> {
        if self.nack_next {
            self.nack_next = false;
            return Err(I2cError::Nack);
        }
        Ok(())
    }
}

impl I2c for MockI2c {
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), I2cError> {
        self.take_nack()?;
        self.writes.push((addr, bytes.to_vec()));
        Ok(())
    }

    fn write_read(&mut self, addr: u8, bytes: &[u8], buffer: &mut [u8]) -> Result<(), I2cError> {
        self.take_nack()?;
        self.writes.push((addr, bytes.to_vec()));
        let answer = self.reads.pop_front().ok_or(I2cError::NoResponseQueued)?;
        if answer.len() != buffer.len() {
            panic!(
                "MockI2c: queued answer has {} bytes but the driver asked for {}",
                answer.len(),
                buffer.len()
            );
        }
        buffer.copy_from_slice(&answer);
        Ok(())
    }
}

pub fn read_temperature_c(i2c: &mut impl I2c) -> Result<f32, I2cError> {
    let mut buf = [0u8; 2];
    i2c.write_read(TMP102_ADDR, &[0x00], &mut buf)?;
    let raw = i16::from_be_bytes(buf) >> 4;
    Ok(raw as f32 * 0.0625)
}

pub fn enter_shutdown(i2c: &mut impl I2c) -> Result<(), I2cError> {
    i2c.write(TMP102_ADDR, &[0x01, 0x61, 0xA0])
}

pub fn assert_close(actual: f32, expected: f32, tol: f32) -> Result<(), String> {
    if (actual - expected).abs() <= tol {
        Ok(())
    } else {
        Err(format!("expected {expected} ± {tol}, got {actual}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_negative_temperature() -> Result<(), String> {
        let mut bus = MockI2c::new();
        bus.queue_read(&[0xE7, 0x00]);
        let t = read_temperature_c(&mut bus).map_err(|e| format!("{e:?}"))?;
        assert_close(t, -25.0, 1e-6)
    }

    #[test]
    fn shutdown_reports_nack() {
        let mut bus = MockI2c::new();
        bus.fail_next();
        assert_eq!(enter_shutdown(&mut bus), Err(I2cError::Nack), "a NACK must reach the caller");
        assert!(bus.writes().is_empty(), "a NACKed write is not recorded");
    }
}
