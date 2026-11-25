//! Chapter 18 — Trait objects & the state pattern
//! Press Ctrl+Enter to compile and run the tests.

// ---------- part 1: a plug-in sensor bus ----------

/// Every device on the bus implements this. Given: don't change the trait.
pub trait Sensor {
    fn name(&self) -> &str;
    fn read(&mut self) -> f32;
    fn unit(&self) -> &str {
        "V"
    }
}

pub struct Thermistor {
    pub name: String,
    pub celsius: f32,
    pub drift_per_read: f32,
}

/// TODO 1a: read() returns the current celsius, THEN adds drift_per_read. Unit "°C".
impl Sensor for Thermistor {
    fn name(&self) -> &str {
        todo!()
    }
    fn read(&mut self) -> f32 {
        todo!()
    }
}

pub struct Photodiode {
    pub name: String,
    pub volts: f32,
}

/// TODO 1b: read() returns volts. Keep the default unit.
impl Sensor for Photodiode {
    fn name(&self) -> &str {
        todo!()
    }
    fn read(&mut self) -> f32 {
        todo!()
    }
}

/// TODO 2: "thermistor" -> Thermistor (25.0 °C, no drift), "photodiode" -> Photodiode (1.2 V),
/// anything else -> None
pub fn sensor_from_config(kind: &str, name: &str) -> Option<Box<dyn Sensor>> {
    todo!()
}

/// TODO 3: read every sensor once, format "name: value unit" with 1 decimal
pub fn poll_all(bus: &mut [Box<dyn Sensor>]) -> Vec<String> {
    todo!()
}

/// TODO 4: average of n reads (n = 0 -> 0.0). Generic = static dispatch.
/// `?Sized` lets S also be `dyn Sensor` (an unsized type), so `bus[0].as_mut()` works too.
pub fn average_reading<S: Sensor + ?Sized>(sensor: &mut S, n: u32) -> f32 {
    todo!()
}

// ---------- part 2: the state pattern ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Start,
    Stop,
    Export,
    Discard,
}

/// Given: don't change the trait.
pub trait State {
    fn name(&self) -> &'static str;
    fn next(self: Box<Self>, event: Event) -> Box<dyn State>;
    fn is_recording(&self) -> bool {
        false
    }
}

pub struct Idle;
pub struct Recording;
pub struct Review;

/// TODO 5: Idle --Start--> Recording, everything else stays Idle
impl State for Idle {
    fn name(&self) -> &'static str {
        todo!()
    }
    fn next(self: Box<Self>, event: Event) -> Box<dyn State> {
        todo!()
    }
}

/// TODO 5: Recording --Stop--> Review, --Discard--> Idle, else stay. is_recording() is true.
impl State for Recording {
    fn name(&self) -> &'static str {
        todo!()
    }
    fn next(self: Box<Self>, event: Event) -> Box<dyn State> {
        todo!()
    }
}

/// TODO 5: Review --Export or Discard--> Idle, else stay
impl State for Review {
    fn name(&self) -> &'static str {
        todo!()
    }
    fn next(self: Box<Self>, event: Event) -> Box<dyn State> {
        todo!()
    }
}

pub struct Recorder {
    state: Option<Box<dyn State>>,
}

/// TODO 6: the context object that owns the current state
impl Recorder {
    pub fn new() -> Self {
        todo!()
    }

    pub fn handle(&mut self, event: Event) {
        todo!()
    }

    pub fn state_name(&self) -> &'static str {
        todo!()
    }

    pub fn is_recording(&self) -> bool {
        todo!()
    }
}
