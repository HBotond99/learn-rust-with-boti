//! Chapter 8.3 — HashMap: an image histogram
//! Press Ctrl+Enter to compile and run the tests.

use std::collections::HashMap;

/// TODO 1: count each intensity with the entry API (no zero entries)
pub fn histogram(pixels: &[u8]) -> HashMap<u8, u32> {
    todo!()
}

/// TODO 2: intensity with the highest count; ties -> smallest intensity; empty -> None
pub fn most_frequent(hist: &HashMap<u8, u32>) -> Option<u8> {
    todo!()
}

/// TODO 3: the same counts as a fixed array (the MCU way)
pub fn dense_histogram(pixels: &[u8]) -> [u32; 256] {
    todo!()
}

/// TODO 4: histogram-equalization lookup table (identity if nothing to stretch)
pub fn equalization_lut(hist: &HashMap<u8, u32>) -> [u8; 256] {
    todo!()
}

/// TODO 5: map every pixel through the lookup table
pub fn apply_lut(pixels: &[u8], lut: &[u8; 256]) -> Vec<u8> {
    todo!()
}
