use std::cmp::Ordering;
use std::num::ParseFloatError;

pub fn parse_reading(line: &str) -> Result<f32, ParseFloatError> {
    line.trim().parse()
}

pub fn compare_reading(measured: f32, target: f32, tolerance: f32) -> Ordering {
    if measured < target - tolerance {
        Ordering::Less
    } else if measured > target + tolerance {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

pub fn respond(line: &str, target: f32, tolerance: f32) -> &'static str {
    match parse_reading(line) {
        Ok(v) if v.is_finite() => match compare_reading(v, target, tolerance) {
            Ordering::Less => "too low",
            Ordering::Greater => "too high",
            Ordering::Equal => "ok",
        },
        _ => "invalid",
    }
}

pub fn run_wizard(lines: &[&str], target: f32, tolerance: f32) -> Result<usize, &'static str> {
    let mut used = 0;
    for line in lines {
        used += 1;
        if line.trim() == "q" {
            return Err("aborted");
        }
        if respond(line, target, tolerance) == "ok" {
            return Ok(used);
        }
    }
    Err("no input")
}
