# Task: a threaded acquisition pipeline

## 1 · `block_stats(index: usize, block: &[f32]) -> BlockStats`
Return a `BlockStats { index, rms, peak }` for one block of samples:
- `rms` = √(mean of the squares)
- `peak` = the largest **absolute** value
- an empty block gives `rms = 0.0` and `peak = 0.0`

This is a plain function. No threads yet.

## 2 · `run_pipeline(samples: Vec<f32>, block_size: usize) -> Vec<BlockStats>`
A two-thread pipeline:
- an **acquisition thread** owns `samples`, splits them into blocks of `block_size` (the last block may be shorter) and sends `(index, Vec<f32>)` over a channel;
- a **processing thread** receives the blocks, computes `block_stats` and sends the results over a second channel;
- the calling thread collects the results, **joins both threads** and returns them **sorted by `index`**.

If `block_size` is `0`, return an empty `Vec` (don't spawn anything).

## 3 · `merge_sensors(sensors: Vec<Vec<u16>>) -> Vec<Reading>`
Spawn **one thread per sensor**. Sensor `id` (its position in `sensors`) sends a `Reading { sensor: id, seq, value }` for each of its values, where `seq` is the value's position. All threads share one channel (clone the sender). Return every reading, sorted by `seq` first, then by `sensor`.

## 4 · `parallel_rows(image: &mut [u8], width: usize, threads: usize, f) -> usize`
Process a grayscale image (row-major, `image.len()` is a multiple of `width`) with **scoped threads**:
- `height = image.len() / width`. Use `threads` clamped to `1..=height`.
- Split the image into strips of `rows_per_strip = height.div_ceil(threads)` rows (`chunks_mut(rows_per_strip * width)`) and spawn one scoped thread per strip.
- Each thread calls `f(y, row)` for every row in its strip, where `y` is the row's index in the **whole** image and `row` is a `&mut [u8]` of length `width`.
- Return the number of strips (= threads spawned).
- If `width == 0` or the image is empty, return `0` and do nothing.

The tests check that your strips really ran on separate threads.

```hint
For 2, the shape is:

    let (raw_tx, raw_rx) = mpsc::channel::<(usize, Vec<f32>)>();
    let (res_tx, res_rx) = mpsc::channel::<BlockStats>();
    let acq = thread::spawn(move || {
        for (i, block) in samples.chunks(block_size).enumerate() {
            raw_tx.send((i, block.to_vec())).unwrap();
        }
    });

The processing thread is `for (i, block) in raw_rx { … }`. Collect with `res_rx.iter().collect()`, then `join()` both handles.
```

```hint
For 3, clone the sender inside the loop: `let tx = tx.clone();` then `thread::spawn(move || …)`. After the loop, `drop(tx)`: otherwise the receiver waits forever for the original sender. Sort with `sort_by_key(|r| (r.seq, r.sensor))`.
```

```hint
For 4, inside `thread::scope(|s| { … })`, enumerate the strips: strip `k` starts at row `k * rows_per_strip`. Take `let f = &f;` before `s.spawn(move || …)` so each thread gets a shared reference to the closure, not the closure itself.
```
