use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub count: u64,
    pub sum: i64,
    pub min: i32,
    pub max: i32,
}

impl Stats {
    pub fn new() -> Self {
        Stats { count: 0, sum: 0, min: i32::MAX, max: i32::MIN }
    }

    pub fn add(&mut self, x: i32) {
        self.count += 1;
        self.sum += i64::from(x);
        self.min = self.min.min(x);
        self.max = self.max.max(x);
    }

    pub fn merge(&mut self, other: &Stats) {
        self.count += other.count;
        self.sum += other.sum;
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
    }

    pub fn mean(&self) -> Option<f64> {
        if self.count == 0 {
            None
        } else {
            Some(self.sum as f64 / self.count as f64)
        }
    }
}

pub fn spawn_accumulators(shared: Arc<Mutex<Stats>>, batches: Vec<Vec<i32>>) -> Vec<JoinHandle<()>> {
    batches
        .into_iter()
        .map(|batch| {
            let shared = Arc::clone(&shared);
            thread::spawn(move || {
                let mut local = Stats::new();
                for x in batch {
                    local.add(x);
                }
                shared.lock().unwrap().merge(&local);
            })
        })
        .collect()
}

pub struct EventCounter {
    count: AtomicU32,
}

impl EventCounter {
    pub fn new() -> Self {
        EventCounter { count: AtomicU32::new(0) }
    }

    pub fn record(&self) -> u32 {
        self.count.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn get(&self) -> u32 {
        self.count.load(Ordering::Relaxed)
    }

    pub fn take(&self) -> u32 {
        self.count.swap(0, Ordering::Relaxed)
    }
}

pub fn spawn_worker<T, R, F>(input: T, f: F) -> JoinHandle<R>
where
    T: Send + 'static,
    R: Send + 'static,
    F: FnOnce(T) -> R + Send + 'static,
{
    thread::spawn(move || f(input))
}
