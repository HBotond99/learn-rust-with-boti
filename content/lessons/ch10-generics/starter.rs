//! Chapter 10.1 — Generic data types
//! Press Ctrl+Enter to compile and run the tests.

/// TODO 1: the largest sample, None for an empty slice
pub fn largest<T: PartialOrd + Copy>(samples: &[T]) -> Option<T> {
    todo!()
}

/// A moving-average filter over the last `size` samples.
/// You may change these private fields.
pub struct MovingAverage<T> {
    window: Vec<T>,
    size: usize,
    next: usize,
}

impl<T: Copy + Into<f64>> MovingAverage<T> {
    /// TODO 2a: empty filter; panic if size == 0
    pub fn new(size: usize) -> Self {
        todo!()
    }

    /// TODO 2b: add a sample, return the mean of the last `size` samples
    /// (or of all samples so far while the window is not full yet)
    pub fn push(&mut self, sample: T) -> f64 {
        todo!()
    }
}

/// First-order low-pass: y += alpha * (x - y)
pub struct ExpFilter {
    alpha: f64,
    state: Option<f64>,
}

impl ExpFilter {
    /// TODO 3a
    pub fn new(alpha: f64) -> Self {
        todo!()
    }

    /// TODO 3b: a generic method; the first sample initializes the state
    pub fn update<T: Into<f64>>(&mut self, x: T) -> f64 {
        todo!()
    }

    /// TODO 3c: None before the first sample
    pub fn value(&self) -> Option<f64> {
        todo!()
    }
}

/// A timestamped measurement of any type
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading<T> {
    pub value: T,
    pub timestamp_ms: u32,
}

impl<T> Reading<T> {
    /// TODO 4a: works for every T
    pub fn new(value: T, timestamp_ms: u32) -> Self {
        todo!()
    }
}

impl<T: Copy + Into<f64>> Reading<T> {
    /// TODO 4b: slope in units per second; 0.0 if `later` is not later
    pub fn rate_per_s(&self, later: &Reading<T>) -> f64 {
        todo!()
    }
}

impl Reading<f32> {
    /// TODO 4c: volts -> millivolts, rounded to nearest
    pub fn to_millivolts(&self) -> Reading<i32> {
        todo!()
    }
}
