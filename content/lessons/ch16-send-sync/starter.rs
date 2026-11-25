//! Chapter 16.3–16.4 — Mutex, Arc, atomics, Send & Sync
//! Press Ctrl+Enter to compile and run the tests.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

/// Running summary of ADC readings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub count: u64,
    pub sum: i64,
    pub min: i32,
    pub max: i32,
}

impl Stats {
    /// TODO 1a: empty summary: count 0, sum 0, min i32::MAX, max i32::MIN
    pub fn new() -> Self {
        todo!()
    }

    /// TODO 1b: add one reading
    pub fn add(&mut self, x: i32) {
        todo!()
    }

    /// TODO 1c: combine another summary into this one
    pub fn merge(&mut self, other: &Stats) {
        todo!()
    }

    /// TODO 1d: average, None when empty
    pub fn mean(&self) -> Option<f64> {
        todo!()
    }
}

/// TODO 2: one thread per batch; each builds a local Stats, then locks `shared` once and merges.
/// Return the handles without joining them.
pub fn spawn_accumulators(shared: Arc<Mutex<Stats>>, batches: Vec<Vec<i32>>) -> Vec<JoinHandle<()>> {
    todo!()
}

/// TODO 3: a lock-free event counter
pub struct EventCounter {
    // add a private AtomicU32 field here
}

impl EventCounter {
    pub fn new() -> Self {
        todo!()
    }

    /// add one event, return the NEW total (one atomic operation)
    pub fn record(&self) -> u32 {
        todo!()
    }

    pub fn get(&self) -> u32 {
        todo!()
    }

    /// return the total and reset to 0, atomically
    pub fn take(&self) -> u32 {
        todo!()
    }
}

/// TODO 4: run f(input) on a new thread. Add the generic parameters and bounds:
/// pub fn spawn_worker<T, R, F>(input: T, f: F) -> JoinHandle<R> where ...
pub fn spawn_worker<T, R, F>(input: T, f: F) -> JoinHandle<R>
where
    F: FnOnce(T) -> R,
{
    todo!()
}
