//! Chapter 12 — An I/O project: imgtool (this file is src/lib.rs)
//! Press Ctrl+Enter to compile and run the tests.

use std::error::Error;
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operation {
    Invert,
    Threshold(u8),
    Equalize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub input: String,
    pub output: String,
    pub op: Operation,
    pub verbose: bool,
}

/// TODO 1: "invert", "equalize", "threshold=N" (N in 0..=255)
pub fn parse_operation(s: &str) -> Result<Operation, &'static str> {
    todo!()
}

impl Config {
    /// TODO 2: args = [program, input, output, operation]; verbose if IMGTOOL_VERBOSE is set
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    /// row-major, one byte per pixel
    pub pixels: Vec<u8>,
}

/// Already done: return the next PGM header token starting at `*pos`,
/// skipping whitespace and `#` comments. Afterwards `*pos` is the index
/// right after the token. None if the input ends first.
pub fn next_token<'a>(bytes: &'a [u8], pos: &mut usize) -> Option<&'a str> {
    loop {
        while *pos < bytes.len() && bytes[*pos].is_ascii_whitespace() {
            *pos += 1;
        }
        if *pos < bytes.len() && bytes[*pos] == b'#' {
            while *pos < bytes.len() && bytes[*pos] != b'\n' {
                *pos += 1;
            }
        } else {
            break;
        }
    }
    let start = *pos;
    while *pos < bytes.len() && !bytes[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
    if start == *pos {
        return None;
    }
    std::str::from_utf8(&bytes[start..*pos]).ok()
}

/// TODO 3: binary PGM (P5, maxval 255) -> Image
pub fn parse_pgm(bytes: &[u8]) -> Result<Image, String> {
    todo!()
}

/// TODO 4: "P5\n{w} {h}\n255\n" + pixels
pub fn to_pgm(img: &Image) -> Vec<u8> {
    todo!()
}

impl Image {
    /// TODO 5a: v -> 255 - v
    pub fn invert(&mut self) {
        todo!()
    }

    /// TODO 5b: v >= t -> 255, else 0
    pub fn threshold(&mut self, t: u8) {
        todo!()
    }

    /// TODO 5c: histogram equalization (unchanged if all pixels are equal)
    pub fn equalize(&mut self) {
        todo!()
    }

    /// TODO 5d
    pub fn apply(&mut self, op: Operation) {
        todo!()
    }
}

/// TODO 6: read, parse, apply, write; eprintln! a line if verbose
pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    todo!()
}
