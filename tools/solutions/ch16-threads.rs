use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockStats {
    pub index: usize,
    pub rms: f32,
    pub peak: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    pub sensor: usize,
    pub seq: usize,
    pub value: u16,
}

pub fn block_stats(index: usize, block: &[f32]) -> BlockStats {
    if block.is_empty() {
        return BlockStats { index, rms: 0.0, peak: 0.0 };
    }
    let mean_sq = block.iter().map(|x| x * x).sum::<f32>() / block.len() as f32;
    let peak = block.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    BlockStats { index, rms: mean_sq.sqrt(), peak }
}

pub fn run_pipeline(samples: Vec<f32>, block_size: usize) -> Vec<BlockStats> {
    if block_size == 0 {
        return Vec::new();
    }
    let (raw_tx, raw_rx) = mpsc::channel::<(usize, Vec<f32>)>();
    let (res_tx, res_rx) = mpsc::channel::<BlockStats>();

    let acq = thread::spawn(move || {
        for (i, block) in samples.chunks(block_size).enumerate() {
            raw_tx.send((i, block.to_vec())).unwrap();
        }
    });
    let proc = thread::spawn(move || {
        for (i, block) in raw_rx {
            res_tx.send(block_stats(i, &block)).unwrap();
        }
    });

    let mut results: Vec<BlockStats> = res_rx.iter().collect();
    acq.join().unwrap();
    proc.join().unwrap();
    results.sort_by_key(|b| b.index);
    results
}

pub fn merge_sensors(sensors: Vec<Vec<u16>>) -> Vec<Reading> {
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::new();
    for (id, values) in sensors.into_iter().enumerate() {
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            for (seq, value) in values.into_iter().enumerate() {
                tx.send(Reading { sensor: id, seq, value }).unwrap();
            }
        }));
    }
    drop(tx);
    let mut all: Vec<Reading> = rx.iter().collect();
    for h in handles {
        h.join().unwrap();
    }
    all.sort_by_key(|r| (r.seq, r.sensor));
    all
}

pub fn parallel_rows<F>(image: &mut [u8], width: usize, threads: usize, f: F) -> usize
where
    F: Fn(usize, &mut [u8]) + Sync,
{
    if width == 0 || image.is_empty() {
        return 0;
    }
    let height = image.len() / width;
    let threads = threads.clamp(1, height);
    let rows_per_strip = height.div_ceil(threads);
    let mut strips = 0;
    thread::scope(|s| {
        for (k, strip) in image.chunks_mut(rows_per_strip * width).enumerate() {
            strips += 1;
            let f = &f;
            s.spawn(move || {
                for (r, row) in strip.chunks_mut(width).enumerate() {
                    f(k * rows_per_strip + r, row);
                }
            });
        }
    });
    strips
}
