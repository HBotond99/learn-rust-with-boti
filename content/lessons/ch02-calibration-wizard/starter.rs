//! Chapter 2 — Reading input, parsing, comparing: a calibration wizard
//! Press Ctrl+Enter to compile and run the tests.

use std::cmp::Ordering;
use std::num::ParseFloatError;

/// TODO 1: trim the raw line (spaces, \r, \n) and parse it as an f32
pub fn parse_reading(line: &str) -> Result<f32, ParseFloatError> {
    todo!()
}

/// TODO 2: Less below target - tolerance, Greater above target + tolerance,
/// Equal inside the band (edges included)
pub fn compare_reading(measured: f32, target: f32, tolerance: f32) -> Ordering {
    todo!()
}

/// TODO 3: the wizard's reply to one line:
/// "invalid" (no number, or nan/inf), "too low", "too high" or "ok"
pub fn respond(line: &str, target: f32, tolerance: f32) -> &'static str {
    todo!()
}

/// TODO 4: run a whole session.
/// "q" -> Err("aborted"), first "ok" -> Ok(lines used), out of lines -> Err("no input")
pub fn run_wizard(lines: &[&str], target: f32, tolerance: f32) -> Result<usize, &'static str> {
    todo!()
}
