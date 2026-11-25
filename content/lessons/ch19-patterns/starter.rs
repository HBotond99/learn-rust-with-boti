//! Chapter 19 — Patterns: slice patterns, guards, @ bindings, ranges
//! Press Ctrl+Enter to compile and run the tests.
//!
//! Frame format (all multi-byte values big-endian):
//!
//!     [0xAA, len, kind, payload (len bytes)…, checksum]
//!
//! checksum = wrapping sum of every byte between the sync byte and the checksum (len, kind, payload).

/// A decoded message. Given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    Ping,                                      // kind 0x00, no payload
    Temperature { sensor: u8, centi_c: i16 },  // kind 0x01, [sensor, hi, lo]
    HeartRate(u8),                             // kind 0x02, [bpm], valid 20..=250
    Accel { x: i16, y: i16, z: i16 },          // kind 0x03, [xh, xl, yh, yl, zh, zl]
}

/// Why a frame was rejected. Given.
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

/// Body-temperature classes. Given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempClass {
    Hypothermia,
    Normal,
    Fever,
    Hyperpyrexia,
}

/// TODO 1: wrapping sum of the bytes
pub fn checksum(bytes: &[u8]) -> u8 {
    todo!()
}

/// TODO 2: decode one complete frame (see task.md for the order of checks)
pub fn decode(frame: &[u8]) -> Result<Message, DecodeError> {
    todo!()
}

/// TODO 3: split a byte stream into frames, skipping garbage before each 0xAA,
/// ignoring an incomplete frame at the end
pub fn decode_stream(bytes: &[u8]) -> Vec<Result<Message, DecodeError>> {
    todo!()
}

/// TODO 4: < 35.00 °C Hypothermia, < 37.50 Normal, < 40.00 Fever, else Hyperpyrexia
pub fn classify_temp(centi_c: i16) -> TempClass {
    todo!()
}

/// TODO 5: a one-line description of a message for the display
pub fn describe(msg: &Message) -> String {
    todo!()
}
