//! Chapter 20.2–20.4 — Advanced traits & types
//! Press Ctrl+Enter to compile and run the tests.

use std::fmt;
use std::ops::{Add, Div, Mul, Sub};

// Newtypes: same f32 inside, different types to the compiler.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Volts(pub f32);
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Amps(pub f32);
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Ohms(pub f32);
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Watts(pub f32);

// ---------- TODO 1: operator overloading ----------
// Look at each header: `Div<Ohms> for Volts` with `type Output = Amps`
// means `Volts / Ohms -> Amps`. Fill in the bodies.

impl Add for Volts {
    type Output = Volts;
    fn add(self, rhs: Volts) -> Volts {
        todo!()
    }
}

impl Sub for Volts {
    type Output = Volts;
    fn sub(self, rhs: Volts) -> Volts {
        todo!()
    }
}

/// Scaling: Volts * f32 -> Volts (a voltage divider ratio, a gain).
impl Mul<f32> for Volts {
    type Output = Volts;
    fn mul(self, k: f32) -> Volts {
        todo!()
    }
}

/// I = V / R
impl Div<Ohms> for Volts {
    type Output = Amps;
    fn div(self, r: Ohms) -> Amps {
        todo!()
    }
}

/// R = V / I
impl Div<Amps> for Volts {
    type Output = Ohms;
    fn div(self, i: Amps) -> Ohms {
        todo!()
    }
}

/// P = V * I
impl Mul<Amps> for Volts {
    type Output = Watts;
    fn mul(self, i: Amps) -> Watts {
        todo!()
    }
}

/// V = I * R
impl Mul<Ohms> for Amps {
    type Output = Volts;
    fn mul(self, r: Ohms) -> Volts {
        todo!()
    }
}

/// "3.300 V": three decimals, a space, the unit.
impl fmt::Display for Volts {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

// ---------- TODO 2: a trait with an associated type ----------

pub trait Sensor {
    type Output;
    fn read(&mut self) -> Self::Output;
}

/// Current sense resistor: measures the voltage drop, reports Amps.
pub struct ShuntMonitor {
    pub shunt: Ohms,
    pub drops: Vec<Volts>,
    pub pos: usize,
}

impl ShuntMonitor {
    /// TODO 2: start at position 0
    pub fn new(shunt: Ohms, drops: Vec<Volts>) -> ShuntMonitor {
        todo!()
    }
}

impl Sensor for ShuntMonitor {
    type Output = Amps;
    /// TODO 2: next drop / shunt; after the last sample, start over
    fn read(&mut self) -> Amps {
        todo!()
    }
}

/// Voltage + current pairs, reports Watts.
pub struct PowerMeter {
    pub samples: Vec<(Volts, Amps)>,
    pub pos: usize,
}

impl PowerMeter {
    /// TODO 2: start at position 0
    pub fn new(samples: Vec<(Volts, Amps)>) -> PowerMeter {
        todo!()
    }
}

impl Sensor for PowerMeter {
    type Output = Watts;
    /// TODO 2: next V * I; wraps around like ShuntMonitor
    fn read(&mut self) -> Watts {
        todo!()
    }
}

/// TODO 2: call `read()` n times and collect the outputs
pub fn read_n<S: Sensor>(sensor: &mut S, n: usize) -> Vec<S::Output> {
    todo!()
}

// ---------- TODO 3: type alias + function pointers ----------

pub type Conversion = fn(f32) -> f32;

pub fn celsius_to_kelvin(c: f32) -> f32 {
    todo!()
}

pub fn celsius_to_fahrenheit(c: f32) -> f32 {
    todo!()
}

pub fn millivolts_to_volts(mv: f32) -> f32 {
    todo!()
}

/// TODO 3: ("C->K", …), ("C->F", …), ("mV->V", …), ("V->mV", …)
/// The last one has no named function: use a non-capturing closure.
pub fn conversion_table() -> Vec<(&'static str, Conversion)> {
    todo!()
}

/// TODO 3: look `name` up in the table; None if it isn't there
pub fn convert(name: &str, x: f32) -> Option<f32> {
    todo!()
}

/// TODO 3: apply each conversion in order (an empty chain returns x)
pub fn apply_chain(chain: &[Conversion], x: f32) -> f32 {
    todo!()
}

// ---------- TODO 4: the never type ----------

/// TODO 4: panic with the message "HALT: {reason}". Returns `!`.
pub fn halt(reason: &str) -> ! {
    todo!()
}

/// TODO 4: v / r, but call halt("short circuit") if r <= 0
pub fn checked_current(v: Volts, r: Ohms) -> Amps {
    todo!()
}
