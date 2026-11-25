//! Chapter 10.3 — Lifetimes: zero-copy packet parsing
//! Press Ctrl+Enter to compile and run the tests.

pub const SYNC: u8 = 0xAA;

/// One frame: [SYNC][len][payload…][checksum], borrowed from the receive buffer
#[derive(Debug, PartialEq)]
pub struct Frame<'a> {
    pub header: &'a [u8],
    pub payload: &'a [u8],
    pub checksum: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParseError {
    TooShort,
    BadSync,
    Truncated,
    BadChecksum,
}

/// TODO 1: parse one frame at the start of buf (check order: TooShort, BadSync, Truncated, BadChecksum)
pub fn parse_frame<'a>(buf: &'a [u8]) -> Result<Frame<'a>, ParseError> {
    todo!()
}

impl<'a> Frame<'a> {
    /// TODO 2: header + payload + checksum byte
    pub fn wire_len(&self) -> usize {
        todo!()
    }
}

impl ParseError {
    /// TODO 3: a different message for each variant
    pub fn describe(&self) -> &'static str {
        todo!()
    }
}

/// TODO 4: the longer payload; a on a tie
pub fn longer_payload<'a>(a: &Frame<'a>, b: &Frame<'a>) -> &'a [u8] {
    todo!()
}

/// Walks through a receive buffer, resynchronizing on garbage
pub struct FrameReader<'a> {
    buf: &'a [u8],
    pos: usize,
    skipped: usize,
}

impl<'a> FrameReader<'a> {
    /// TODO 5a
    pub fn new(buf: &'a [u8]) -> Self {
        todo!()
    }

    /// TODO 5b: next valid frame; skip one byte on any error; None at the end
    pub fn next_frame(&mut self) -> Option<Frame<'a>> {
        todo!()
    }

    /// TODO 5c
    pub fn skipped(&self) -> usize {
        todo!()
    }
}

/// TODO 6: longest run of samples with 0 < s < full_scale (first one on a tie)
pub fn longest_valid_run<'a>(samples: &'a [u16], full_scale: u16) -> &'a [u16] {
    todo!()
}
