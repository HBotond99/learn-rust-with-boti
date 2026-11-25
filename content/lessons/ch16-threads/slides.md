# Threads: more than one thing at a time

```rust
use std::thread;

let handle = thread::spawn(|| {
    for i in 0..3 {
        println!("acquire block {i}");
    }
});

println!("main keeps going");
handle.join().unwrap();      // wait for the thread to finish
```

- `thread::spawn(closure)` starts an **OS thread** and returns a `JoinHandle<T>`.
- `handle.join()` blocks until the thread ends and gives you `Result<T, _>`: `Err` if the thread panicked.
- When `main` returns, the process ends and **all other threads are killed**, finished or not.

```why
A data-acquisition program has jobs that naturally overlap: reading the ADC, filtering, drawing the plot. If they run one after the other, a slow display stalls the sampling and you **lose samples**. Threads let each stage run at its own pace.
```

```book
[16.1 Using Threads to Run Code Simultaneously](https://doc.rust-lang.org/book/ch16-01-threads.html) · [16.2 Message Passing](https://doc.rust-lang.org/book/ch16-02-message-passing.html)
```

---

# `move` closures: give the data to the thread

```rust
let samples = vec![0.1, 0.4, -0.2];

let h = thread::spawn(|| {
    samples.len()            // ❌ error[E0373]: closure may outlive the current
});                          //    function, but it borrows `samples`
```

The new thread could outlive the function that created `samples`, so a borrow could dangle. The fix is to **move** ownership into the thread:

```rust
let h = thread::spawn(move || samples.len());   // ✅ the thread owns `samples` now
let n = h.join().unwrap();                       // the return value comes back via join
// println!("{samples:?}");                      // ❌ moved
```

```visual
{ "type": "bindings", "title": "Who owns the buffer?",
  "code": "let samples = vec![0.1, 0.4, -0.2];\nlet h = thread::spawn(move || samples.len());\nlet n = h.join().unwrap();\nprintln!(\"{samples:?}\");",
  "steps": [
    { "line": 0, "slots": [{ "name": "samples", "type": "Vec<f32>", "value": "→ heap [0.1, 0.4, -0.2]" }], "note": "main owns the sample buffer." },
    { "line": 1, "slots": [{ "name": "samples", "type": "Vec<f32>", "value": "moved into thread" }, { "name": "h", "type": "JoinHandle<usize>", "value": "thread running" }], "note": "move hands ownership to the new thread. Only it can touch the buffer now." },
    { "line": 2, "slots": [{ "name": "samples", "type": "Vec<f32>", "value": "moved (freed by the thread)" }, { "name": "n", "type": "usize", "value": "3" }], "note": "join waits and returns the closure's value." },
    { "line": 3, "slots": [{ "name": "samples", "type": "Vec<f32>", "value": "moved", "error": true }, { "name": "n", "type": "usize", "value": "3" }], "note": "error[E0382]: borrow of moved value. No data race is possible: main cannot reach the buffer anymore." }
  ] }
```

---

# Channels: pass messages, not memory

```rust
use std::sync::mpsc;          // multiple producer, single consumer

let (tx, rx) = mpsc::channel::<Vec<f32>>();

thread::spawn(move || {
    for block in adc_blocks() {
        tx.send(block).unwrap();     // ownership of the block moves into the channel
    }
});                                   // tx dropped here → channel closes

for block in rx {                     // blocks until a message arrives,
    process(&block);                  // ends when every sender is gone
}
```

- `send` **moves** the value: after sending a buffer, the producer can't touch it. A DMA-style hand-over, enforced by the compiler.
- `rx.recv()` blocks; `rx.try_recv()` doesn't; `for x in rx` loops until the channel closes.

```eng
This is the classic **producer → consumer queue**: an ISR fills a buffer, a task drains it. In Embassy it's `embassy_sync::channel::Channel`; in FreeRTOS, `xQueueSend`/`xQueueReceive`. Same shape, same reason: stages talk through a queue instead of sharing variables.
```

---

# A pipeline of stages

```text
 ┌─────────────┐  (index, block)  ┌─────────────┐  BlockStats  ┌──────────┐
 │ acquisition │ ───────────────► │ processing  │ ───────────► │ display  │
 │   thread    │     channel 1    │   thread    │   channel 2  │  (main)  │
 └─────────────┘                  └─────────────┘              └──────────┘
```

```rust
let (raw_tx, raw_rx) = mpsc::channel();
let (res_tx, res_rx) = mpsc::channel();

let acq  = thread::spawn(move || { /* chunk samples, raw_tx.send((i, block)) */ });
let proc = thread::spawn(move || {
    for (i, block) in raw_rx { res_tx.send(stats(i, &block)).unwrap(); }
});
let results: Vec<_> = res_rx.iter().collect();   // main = display stage
```

Each stage owns its own data. The only shared things are the channels. Every stage ends on its own when its input channel closes: shutdown propagates down the pipe.

---

# Multiple producers: `tx.clone()`

```rust
let (tx, rx) = mpsc::channel();
for (id, sensor) in sensors.into_iter().enumerate() {
    let tx = tx.clone();                    // one sender per thread
    thread::spawn(move || {
        for (seq, v) in sensor.into_iter().enumerate() {
            tx.send(Reading { sensor: id, seq, value: v }).unwrap();
        }
    });
}
drop(tx);                                   // ⚠ drop the original!
let mut all: Vec<Reading> = rx.iter().collect();
```

- `rx` stops only when **all** senders are dropped. Forget `drop(tx)` and the `for`/`collect` waits forever.
- Messages from different threads **interleave in any order**. If order matters, put an index or timestamp in the message and sort at the end. **Never test on arrival order.**

---

# Scoped threads: borrow instead of move

`thread::scope` guarantees that every thread spawned inside it **finishes before the scope returns**. So the threads may **borrow** local data, even mutably, without `move` or `Arc`.

```rust
let mut image = vec![0u8; 64 * 48];
thread::scope(|s| {
    for strip in image.chunks_mut(64 * 12) {     // 4 disjoint &mut strips
        s.spawn(move || {
            for px in strip.iter_mut() { *px = 255 - *px; }
        });
    }
});                                            // all threads joined here
save(&image);                                  // ✅ image is ours again
```

- `chunks_mut` hands out **non-overlapping** `&mut` slices, so the borrow checker proves no two threads write the same pixel.
- A closure shared by all threads needs `Fn + Sync`; pass `&f` into each spawn.

```eng
Splitting an image into strips is how ISPs and GPU kernels parallelise convolution: each core gets its own band of rows. The same `chunks_mut` trick splits a DMA buffer into a half that the hardware writes and a half the CPU processes (ping-pong buffering).
```

---

# Embedded view: what's a "thread" on an ESP32-C3?

| PC (std) | ESP32-C3 |
|---|---|
| `thread::spawn` | No OS threads in bare-metal `no_std`. Concurrency is **interrupts** + an async executor (Embassy, next chapter). With `esp-idf-svc` (std on FreeRTOS), `std::thread` does work. |
| `mpsc::channel` | `embassy_sync::channel::Channel<M, T, N>`: fixed capacity, no heap |
| `thread::scope` | no direct equivalent; split buffers with `split_at_mut` and hand halves to DMA / ISR |

The single-core C3 runs one instruction stream, but the **design** is the same: independent stages, data moved through queues, nobody sharing a buffer by accident.

---

# Recap

- `thread::spawn(move || …)` starts a thread that **owns** its data; `join()` waits and returns its value.
- `mpsc::channel()`: `send` moves a value to the receiver; `for x in rx` ends when every sender is dropped.
- Multiple producers: `tx.clone()` per thread, then `drop(tx)`. Order across threads is not defined, so tag messages with an index.
- `thread::scope` lets threads **borrow** local data; `chunks_mut` gives each thread its own `&mut` strip.

**Task:** build an acquisition → processing pipeline that computes RMS per block, merge readings from several sensor threads, and process image strips in parallel with scoped threads.
