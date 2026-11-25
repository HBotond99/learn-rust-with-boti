pub fn largest<T: PartialOrd + Copy>(samples: &[T]) -> Option<T> {
    let mut max = *samples.first()?;
    for &s in samples {
        if s > max {
            max = s;
        }
    }
    Some(max)
}

pub struct MovingAverage<T> {
    window: Vec<T>,
    size: usize,
    next: usize,
}

impl<T: Copy + Into<f64>> MovingAverage<T> {
    pub fn new(size: usize) -> Self {
        assert!(size > 0, "window size must be at least 1");
        MovingAverage { window: Vec::with_capacity(size), size, next: 0 }
    }

    pub fn push(&mut self, sample: T) -> f64 {
        if self.window.len() < self.size {
            self.window.push(sample);
        } else {
            self.window[self.next] = sample;
            self.next = (self.next + 1) % self.size;
        }
        let mut sum = 0.0;
        for &s in &self.window {
            let x: f64 = s.into();
            sum += x;
        }
        sum / self.window.len() as f64
    }
}

pub struct ExpFilter {
    alpha: f64,
    state: Option<f64>,
}

impl ExpFilter {
    pub fn new(alpha: f64) -> Self {
        ExpFilter { alpha, state: None }
    }

    pub fn update<T: Into<f64>>(&mut self, x: T) -> f64 {
        let x: f64 = x.into();
        let y = match self.state {
            None => x,
            Some(s) => s + self.alpha * (x - s),
        };
        self.state = Some(y);
        y
    }

    pub fn value(&self) -> Option<f64> {
        self.state
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading<T> {
    pub value: T,
    pub timestamp_ms: u32,
}

impl<T> Reading<T> {
    pub fn new(value: T, timestamp_ms: u32) -> Self {
        Reading { value, timestamp_ms }
    }
}

impl<T: Copy + Into<f64>> Reading<T> {
    pub fn rate_per_s(&self, later: &Reading<T>) -> f64 {
        if later.timestamp_ms <= self.timestamp_ms {
            return 0.0;
        }
        let a: f64 = self.value.into();
        let b: f64 = later.value.into();
        let dt = (later.timestamp_ms - self.timestamp_ms) as f64 / 1000.0;
        (b - a) / dt
    }
}

impl Reading<f32> {
    pub fn to_millivolts(&self) -> Reading<i32> {
        Reading { value: (self.value * 1000.0).round() as i32, timestamp_ms: self.timestamp_ms }
    }
}
