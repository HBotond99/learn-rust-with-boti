# Task: shared statistics for a multi-channel monitor

## 1 · `Stats`: `new`, `add`, `merge`, `mean`
`Stats { count: u64, sum: i64, min: i32, max: i32 }` summarises ADC readings.
- `Stats::new()`: `count = 0`, `sum = 0`, `min = i32::MAX`, `max = i32::MIN` (so the first `add` always wins).
- `add(&mut self, x: i32)`: count it, add it to `sum`, update `min`/`max`.
- `merge(&mut self, other: &Stats)`: combine two summaries as if every reading had been added to `self`. Merging an empty `Stats` changes nothing.
- `mean(&self) -> Option<f64>`: `None` when `count == 0`, else `sum / count` as `f64`.

## 2 · `spawn_accumulators(shared: Arc<Mutex<Stats>>, batches: Vec<Vec<i32>>) -> Vec<JoinHandle<()>>`
Spawn **one thread per batch** and return their handles (don't join them: the test does). Each thread sums its batch into a **local** `Stats`, then locks `shared` **once** and merges. After all threads are joined, the test checks the exact totals and that every thread dropped its `Arc` clone.

## 3 · `EventCounter`
A lock-free counter built on `AtomicU32` (the field is private: choose its name).
- `new() -> EventCounter`, starting at 0
- `record(&self) -> u32`: add one event and return the **new** total. Must be a single atomic operation: when 8 threads record at the same time, every caller must get a different number.
- `get(&self) -> u32`: current total
- `take(&self) -> u32`: return the total and reset it to 0 **in one atomic step**

`Ordering::Relaxed` is enough: the count is the only data.

## 4 · `spawn_worker(input: T, f: F) -> JoinHandle<R>`
Run `f(input)` on a new thread. Write the bounds yourself: `T` and `R` must be `Send + 'static`, and `F` must be `FnOnce(T) -> R + Send + 'static`.

```hint
For 1, `merge` can't just copy `other.min`: use `self.min = self.min.min(other.min)`. Because an empty `Stats` has `min = i32::MAX` and `max = i32::MIN`, `min`/`max` merging works without a special case. For `sum`, convert with `x as i64` (or `i64::from(x)`).
```

```hint
For 2:

    let shared = Arc::clone(&shared);
    thread::spawn(move || {
        let mut local = Stats::new();
        for x in batch { local.add(x); }
        shared.lock().unwrap().merge(&local);
    })

Collect the handles with `.map(…).collect()` or push them into a `Vec`.
```

```hint
For 3, `fetch_add(1, Ordering::Relaxed)` returns the **old** value, so add 1 to it. `swap(0, …)` returns the old value and stores the new one atomically.
```

```hint
For 4, the signature is

    pub fn spawn_worker<T, R, F>(input: T, f: F) -> JoinHandle<R>
    where
        T: Send + 'static,
        …

and the body is one line with a `move` closure.
```
