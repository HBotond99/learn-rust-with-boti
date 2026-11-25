# `Mutex<T>`: one at a time

Channels move data between stages. Sometimes several threads really must update **one** value: a running statistic, a fault counter, a config table.

```rust
use std::sync::Mutex;

let stats = Mutex::new(Stats::new());
{
    let mut s = stats.lock().unwrap();   // MutexGuard<Stats>: blocks until free
    s.add(1023);
}                                        // guard dropped → unlocked
```

- The data lives **inside** the mutex. You can't reach it without `lock()`, so you can't forget to lock.
- `lock()` returns a **guard**; the lock is released when the guard goes out of scope (RAII, like `Drop`).
- `lock()` returns `Err` if another thread panicked while holding it ("poisoned").

```why
In C, a mutex and the data it protects are two unrelated variables, and nothing stops you touching the data without locking. Rust ties them together in the type. A forgotten lock becomes a **compile error** instead of a heisenbug that shows up once a week in the field.
```

```book
[16.3 Shared-State Concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html) · [16.4 Extensible Concurrency with Send and Sync](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html)
```

---

# `Arc<T>`: shared ownership across threads

A spawned thread needs `'static` data (it must own it). To give **several** threads the same mutex, wrap it in an `Arc` (atomically reference-counted pointer):

```rust
use std::sync::{Arc, Mutex};

let shared = Arc::new(Mutex::new(Stats::new()));
let mut handles = vec![];
for batch in batches {
    let shared = Arc::clone(&shared);          // +1 reference, same Stats
    handles.push(thread::spawn(move || {
        let mut local = Stats::new();
        for x in batch { local.add(x); }       // slow work: no lock held
        shared.lock().unwrap().merge(&local);  // lock once, briefly
    }));
}
for h in handles { h.join().unwrap(); }
println!("{:?}", shared.lock().unwrap());
```

- `Arc` = `Rc` with an **atomic** counter, so it's safe to clone from many threads.
- `Arc<Mutex<T>>` is the thread-safe twin of last chapter's `Rc<RefCell<T>>`.
- Keep critical sections **short**: compute locally, lock only to publish.

---

# Deadlock: the bug the compiler can't catch

```rust
// thread A                       // thread B
let p = pump.lock().unwrap();     let a = alarm.lock().unwrap();
let a = alarm.lock().unwrap();    let p = pump.lock().unwrap();   // 💀 both wait forever
```

Rust prevents **data races**, not **deadlocks**. Two rules that prevent most of them:

1. **Lock in a fixed global order.** Always `pump` before `alarm`, everywhere.
2. **Don't hold a guard while waiting** on something else: a channel, a second lock, I/O. Drop it first (`drop(guard)` or end the block).

```eng
This is the **priority-inversion / deadlock** class of failure behind famous embedded incidents (Mars Pathfinder's resets were priority inversion on a mutex). RTOS designs avoid it with lock ordering, priority inheritance, or, like RTIC, by computing lock priorities at compile time.
```

---

# Atomics: lock-free counters

For a single integer or flag, a mutex is overkill. **Atomics** do read-modify-write as one indivisible CPU operation:

```rust
use std::sync::atomic::{AtomicU32, Ordering};

static DROPPED_SAMPLES: AtomicU32 = AtomicU32::new(0);   // no Arc needed for a static

fn on_overrun() {
    DROPPED_SAMPLES.fetch_add(1, Ordering::Relaxed);     // returns the OLD value
}
let n = DROPPED_SAMPLES.load(Ordering::Relaxed);
let old = DROPPED_SAMPLES.swap(0, Ordering::Relaxed);    // read-and-reset
```

**Ordering basics:**

| ordering | use it for |
|---|---|
| `Relaxed` | a standalone counter or statistic: only this value matters |
| `Release` (store) + `Acquire` (load) | a flag that **publishes** other data: "buffer is ready, read it now" |
| `SeqCst` | when unsure; the strongest and simplest to reason about |

`x.store(x.load() + 1)` is **not** atomic: two threads can both read 5 and both write 6. Use `fetch_add`.

---

# `Send` and `Sync`: the marker traits behind it all

- **`Send`**: a value of this type can be **moved** to another thread.
- **`Sync`**: a `&T` can be **shared** between threads (`T: Sync` ⇔ `&T: Send`).

They have no methods. The compiler derives them automatically: a struct is `Send`/`Sync` if all its fields are.

| type | Send | Sync | why |
|---|---|---|---|
| `i32`, `Vec<f32>`, `String` | ✅ | ✅ | plain owned data |
| `Rc<T>` | ❌ | ❌ | non-atomic refcount: two threads cloning = corrupted count |
| `Arc<T>` (T: Send+Sync) | ✅ | ✅ | atomic refcount |
| `RefCell<T>`, `Cell<T>` | ✅ | ❌ | borrow flag isn't thread-safe |
| `Mutex<T>` (T: Send) | ✅ | ✅ | lock makes `&Mutex` shareable |
| `AtomicU32` | ✅ | ✅ | hardware-atomic |

```rust
let rc = Rc::new(5);
thread::spawn(move || println!("{rc}"));
// ❌ error[E0277]: `Rc<i32>` cannot be sent between threads safely
```

---

# Generic over `T: Send + 'static`

`thread::spawn` itself is just a generic function with these bounds:

```rust
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
```

You can write your own helpers with the same bounds:

```rust
fn spawn_worker<T, R, F>(input: T, f: F) -> JoinHandle<R>
where
    T: Send + 'static,             // input may move to the new thread
    R: Send + 'static,             // result may move back
    F: FnOnce(T) -> R + Send + 'static,
{
    thread::spawn(move || f(input))
}
```

`'static` here means "**owns** its data, no borrowed references": a `Vec` is fine, a `&[f32]` into the caller's stack is not.

---

# Embedded mapping: no OS mutex on bare metal

On an ESP32-C3 without an OS, "threads" are **main + interrupt handlers**. An OS mutex would deadlock (the ISR can't wait for main). Instead:

```rust
use core::cell::RefCell;
use critical_section::Mutex;

// (Stats::new must be a `const fn` to be used in a static)
static SAMPLES: Mutex<RefCell<Stats>> = Mutex::new(RefCell::new(Stats::new()));

fn adc_isr() {
    critical_section::with(|cs| {             // interrupts off for this closure
        SAMPLES.borrow_ref_mut(cs).add(read_adc());
    });
}
```

- `critical_section::Mutex` needs a `CriticalSection` token, which you can only get **while interrupts are disabled**: the type system proves exclusivity.
- Counters and flags: atomics. The C3 core is **RV32IMC** (no "A" extension), so `core` offers only atomic `load`/`store` there; `fetch_add` comes from the **`portable-atomic`** crate, which falls back to a short critical section.
- `Send`/`Sync` still apply: `static` items must be `Sync`, which is why `static X: RefCell<…>` is rejected.

---

# Recap

- `Mutex<T>` owns its data; `lock()` gives a guard that unlocks on drop. Keep critical sections short.
- `Arc<Mutex<T>>` shares mutable state between threads (`Rc<RefCell<T>>` is the single-thread version).
- Deadlocks are still possible: fixed lock order, never wait while holding a guard.
- Atomics (`fetch_add`, `swap`, `load`) for counters and flags; `Relaxed` for plain counters.
- `Send` = may move to a thread, `Sync` = may be shared by `&`. `Rc` is neither. Spawn-like APIs need `T: Send + 'static`.

**Task:** a statistics accumulator updated by many threads through `Arc<Mutex<Stats>>`, a lock-free `AtomicU32` event counter, and a generic `spawn_worker<T: Send + 'static>`.
