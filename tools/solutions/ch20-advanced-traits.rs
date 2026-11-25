//! Chapter 20.2–20.4 — Advanced traits & types (reference solution)

use std::fmt;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Volts(pub f32);
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Amps(pub f32);
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Ohms(pub f32);
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Watts(pub f32);

impl Add for Volts {
    type Output = Volts;
    fn add(self, rhs: Volts) -> Volts {
        Volts(self.0 + rhs.0)
    }
}

impl Sub for Volts {
    type Output = Volts;
    fn sub(self, rhs: Volts) -> Volts {
        Volts(self.0 - rhs.0)
    }
}

impl Mul<f32> for Volts {
    type Output = Volts;
    fn mul(self, k: f32) -> Volts {
        Volts(self.0 * k)
    }
}

impl Div<Ohms> for Volts {
    type Output = Amps;
    fn div(self, r: Ohms) -> Amps {
        Amps(self.0 / r.0)
    }
}

impl Div<Amps> for Volts {
    type Output = Ohms;
    fn div(self, i: Amps) -> Ohms {
        Ohms(self.0 / i.0)
    }
}

impl Mul<Amps> for Volts {
    type Output = Watts;
    fn mul(self, i: Amps) -> Watts {
        Watts(self.0 * i.0)
    }
}

impl Mul<Ohms> for Amps {
    type Output = Volts;
    fn mul(self, r: Ohms) -> Volts {
        Volts(self.0 * r.0)
    }
}

impl fmt::Display for Volts {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.3} V", self.0)
    }
}

pub trait Sensor {
    type Output;
    fn read(&mut self) -> Self::Output;
}

pub struct ShuntMonitor {
    pub shunt: Ohms,
    pub drops: Vec<Volts>,
    pub pos: usize,
}

impl ShuntMonitor {
    pub fn new(shunt: Ohms, drops: Vec<Volts>) -> ShuntMonitor {
        ShuntMonitor { shunt, drops, pos: 0 }
    }
}

impl Sensor for ShuntMonitor {
    type Output = Amps;
    fn read(&mut self) -> Amps {
        let v = self.drops[self.pos % self.drops.len()];
        self.pos += 1;
        v / self.shunt
    }
}

pub struct PowerMeter {
    pub samples: Vec<(Volts, Amps)>,
    pub pos: usize,
}

impl PowerMeter {
    pub fn new(samples: Vec<(Volts, Amps)>) -> PowerMeter {
        PowerMeter { samples, pos: 0 }
    }
}

impl Sensor for PowerMeter {
    type Output = Watts;
    fn read(&mut self) -> Watts {
        let (v, i) = self.samples[self.pos % self.samples.len()];
        self.pos += 1;
        v * i
    }
}

pub fn read_n<S: Sensor>(sensor: &mut S, n: usize) -> Vec<S::Output> {
    (0..n).map(|_| sensor.read()).collect()
}

pub type Conversion = fn(f32) -> f32;

pub fn celsius_to_kelvin(c: f32) -> f32 {
    c + 273.15
}

pub fn celsius_to_fahrenheit(c: f32) -> f32 {
    c * 9.0 / 5.0 + 32.0
}

pub fn millivolts_to_volts(mv: f32) -> f32 {
    mv / 1000.0
}

pub fn conversion_table() -> Vec<(&'static str, Conversion)> {
    vec![
        ("C->K", celsius_to_kelvin),
        ("C->F", celsius_to_fahrenheit),
        ("mV->V", millivolts_to_volts),
        ("V->mV", |v| v * 1000.0), // non-capturing closure coerces to fn pointer
    ]
}

pub fn convert(name: &str, x: f32) -> Option<f32> {
    conversion_table()
        .into_iter()
        .find(|(n, _)| *n == name)
        .map(|(_, f)| f(x))
}

pub fn apply_chain(chain: &[Conversion], x: f32) -> f32 {
    chain.iter().fold(x, |acc, f| f(acc))
}

pub fn halt(reason: &str) -> ! {
    panic!("HALT: {reason}")
}

pub fn checked_current(v: Volts, r: Ohms) -> Amps {
    if r.0 > 0.0 { v / r } else { halt("short circuit") }
}
