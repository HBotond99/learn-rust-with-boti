//! Chapter 16.1–16.2 — Threads, move closures, channels, scoped threads
//! Press Ctrl+Enter to compile and run the tests.

use std::sync::mpsc;
use std::thread;

/// Result of the processing stage for one block of samples.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockStats {
    pub index: usize,
    pub rms: f32,
    pub peak: f32,
}

/// One sample from one of several sensor threads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    pub sensor: usize,
    pub seq: usize,
    pub value: u16,
}

/// TODO 1: RMS and peak |x| of one block (empty block -> 0.0, 0.0)
pub fn block_stats(index: usize, block: &[f32]) -> BlockStats {
    todo!()
}

/// TODO 2: acquisition thread -> channel -> processing thread -> channel -> caller.
/// Results sorted by index; block_size 0 -> empty Vec.
pub fn run_pipeline(samples: Vec<f32>, block_size: usize) -> Vec<BlockStats> {
    todo!()
}

/// TODO 3: one thread per sensor, all sending over one channel (clone the sender).
/// Return all readings sorted by (seq, sensor).
pub fn merge_sensors(sensors: Vec<Vec<u16>>) -> Vec<Reading> {
    todo!()
}

/// TODO 4: split the image into horizontal strips, one scoped thread per strip,
/// call f(y, row) for every row. Return the number of strips.
pub fn parallel_rows<F>(image: &mut [u8], width: usize, threads: usize, f: F) -> usize
where
    F: Fn(usize, &mut [u8]) + Sync,
{
    todo!()
}
