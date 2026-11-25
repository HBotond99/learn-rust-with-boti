pub const SYNC: u8 = 0xAA;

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

pub fn parse_frame<'a>(buf: &'a [u8]) -> Result<Frame<'a>, ParseError> {
    if buf.len() < 2 {
        return Err(ParseError::TooShort);
    }
    if buf[0] != SYNC {
        return Err(ParseError::BadSync);
    }
    let len = buf[1] as usize;
    if buf.len() < 2 + len + 1 {
        return Err(ParseError::Truncated);
    }
    let payload = &buf[2..2 + len];
    let mut sum: u8 = 0;
    for &b in payload {
        sum = sum.wrapping_add(b);
    }
    let checksum = buf[2 + len];
    if checksum != sum {
        return Err(ParseError::BadChecksum);
    }
    Ok(Frame { header: &buf[0..2], payload, checksum })
}

impl<'a> Frame<'a> {
    pub fn wire_len(&self) -> usize {
        self.header.len() + self.payload.len() + 1
    }
}

impl ParseError {
    pub fn describe(&self) -> &'static str {
        match self {
            ParseError::TooShort => "buffer too short for a header",
            ParseError::BadSync => "first byte is not the 0xAA sync byte",
            ParseError::Truncated => "frame is longer than the buffer",
            ParseError::BadChecksum => "checksum does not match the payload",
        }
    }
}

pub fn longer_payload<'a>(a: &Frame<'a>, b: &Frame<'a>) -> &'a [u8] {
    if b.payload.len() > a.payload.len() { b.payload } else { a.payload }
}

pub struct FrameReader<'a> {
    buf: &'a [u8],
    pos: usize,
    skipped: usize,
}

impl<'a> FrameReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        FrameReader { buf, pos: 0, skipped: 0 }
    }

    pub fn next_frame(&mut self) -> Option<Frame<'a>> {
        while self.pos < self.buf.len() {
            let rest: &'a [u8] = &self.buf[self.pos..];
            match parse_frame(rest) {
                Ok(f) => {
                    self.pos += f.wire_len();
                    return Some(f);
                }
                Err(_) => {
                    self.pos += 1;
                    self.skipped += 1;
                }
            }
        }
        None
    }

    pub fn skipped(&self) -> usize {
        self.skipped
    }
}

pub fn longest_valid_run<'a>(samples: &'a [u16], full_scale: u16) -> &'a [u16] {
    let (mut best_start, mut best_len) = (0, 0);
    let (mut start, mut len) = (0, 0);
    for (i, &s) in samples.iter().enumerate() {
        if s > 0 && s < full_scale {
            if len == 0 {
                start = i;
            }
            len += 1;
            if len > best_len {
                best_start = start;
                best_len = len;
            }
        } else {
            len = 0;
        }
    }
    &samples[best_start..best_start + best_len]
}
