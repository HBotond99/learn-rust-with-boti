// ---------- part 1: a plug-in sensor bus ----------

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

impl Sensor for Thermistor {
    fn name(&self) -> &str {
        &self.name
    }
    fn read(&mut self) -> f32 {
        let v = self.celsius;
        self.celsius += self.drift_per_read;
        v
    }
    fn unit(&self) -> &str {
        "°C"
    }
}

pub struct Photodiode {
    pub name: String,
    pub volts: f32,
}

impl Sensor for Photodiode {
    fn name(&self) -> &str {
        &self.name
    }
    fn read(&mut self) -> f32 {
        self.volts
    }
}

pub fn sensor_from_config(kind: &str, name: &str) -> Option<Box<dyn Sensor>> {
    match kind {
        "thermistor" => Some(Box::new(Thermistor { name: name.to_string(), celsius: 25.0, drift_per_read: 0.0 })),
        "photodiode" => Some(Box::new(Photodiode { name: name.to_string(), volts: 1.2 })),
        _ => None,
    }
}

pub fn poll_all(bus: &mut [Box<dyn Sensor>]) -> Vec<String> {
    bus.iter_mut()
        .map(|s| {
            let v = s.read();
            format!("{}: {:.1} {}", s.name(), v, s.unit())
        })
        .collect()
}

pub fn average_reading<S: Sensor + ?Sized>(sensor: &mut S, n: u32) -> f32 {
    if n == 0 {
        return 0.0;
    }
    let mut sum = 0.0;
    for _ in 0..n {
        sum += sensor.read();
    }
    sum / n as f32
}

// ---------- part 2: the state pattern ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Start,
    Stop,
    Export,
    Discard,
}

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

impl State for Idle {
    fn name(&self) -> &'static str {
        "Idle"
    }
    fn next(self: Box<Self>, event: Event) -> Box<dyn State> {
        match event {
            Event::Start => Box::new(Recording),
            _ => self,
        }
    }
}

impl State for Recording {
    fn name(&self) -> &'static str {
        "Recording"
    }
    fn next(self: Box<Self>, event: Event) -> Box<dyn State> {
        match event {
            Event::Stop => Box::new(Review),
            Event::Discard => Box::new(Idle),
            _ => self,
        }
    }
    fn is_recording(&self) -> bool {
        true
    }
}

impl State for Review {
    fn name(&self) -> &'static str {
        "Review"
    }
    fn next(self: Box<Self>, event: Event) -> Box<dyn State> {
        match event {
            Event::Export | Event::Discard => Box::new(Idle),
            _ => self,
        }
    }
}

pub struct Recorder {
    state: Option<Box<dyn State>>,
}

impl Recorder {
    pub fn new() -> Self {
        Recorder { state: Some(Box::new(Idle)) }
    }

    pub fn handle(&mut self, event: Event) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.next(event));
        }
    }

    pub fn state_name(&self) -> &'static str {
        self.state.as_ref().map(|s| s.name()).unwrap_or("Invalid")
    }

    pub fn is_recording(&self) -> bool {
        self.state.as_ref().is_some_and(|s| s.is_recording())
    }
}
