# The problem: waiting without blocking

A firmware that blinks an LED **and** samples a sensor, written the blocking way:

```rust
loop {
    led.toggle();
    delay_ms(500);          // CPU spins here for 500 ms…
    let t = sensor.read();  // …so the sensor is read only every 500 ms
}
```

Two jobs with two different periods don't fit in one blocking loop. The classic fixes are an **RTOS** (one thread and one stack per job) or a hand-written **state machine** driven by a timer interrupt.

`async`/`await` gives you the second option, **written like the first**: the compiler turns each `async fn` into a state machine for you.

```why
An RTOS thread needs its own stack (often 2–8 KB each) and a scheduler that pre-empts it. On a 400 KB MCU that adds up, and pre-emption brings back data races. Async tasks share **one stack**, switch only at `.await`, and the waiting state is just a small struct. That's why Embassy can run dozens of tasks on an ESP32-C3.
```

```book
[17 Async and Await](https://doc.rust-lang.org/book/ch17-00-async-await.html) · [17.1 Futures and the Async Syntax](https://doc.rust-lang.org/book/ch17-01-futures-and-syntax.html) · [17.2 Concurrency with Async](https://doc.rust-lang.org/book/ch17-02-concurrency-with-async.html) · [17.3 Working with Any Number of Futures](https://doc.rust-lang.org/book/ch17-03-more-futures.html) · [17.4 Streams](https://doc.rust-lang.org/book/ch17-04-streams.html) · [17.5 Traits for Async](https://doc.rust-lang.org/book/ch17-05-traits-for-async.html) · [17.6 Futures, Tasks, and Threads](https://doc.rust-lang.org/book/ch17-06-futures-tasks-threads.html)
```

---

# `async fn` and `.await`

```rust
async fn blink(led: &Led, clock: &Clock, times: u32) {
    for _ in 0..times {
        led.set(clock.now(), true);
        clock.sleep(100).await;        // ← may pause here
        led.set(clock.now(), false);
        clock.sleep(400).await;        // ← and here
    }
}
```

- Calling `blink(…)` runs **nothing**. It returns a **future**: a value that describes the work. Futures are **lazy**.
- `.await` drives a future to completion. If it isn't ready, the current task **pauses** and lets the executor run something else.
- `.await` is only allowed inside `async` code. Something outside must start the top-level future: the **executor** (`block_on`, `#[embassy_executor::main]`, `#[tokio::main]`).

---

# What a future really is

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
pub enum Poll<T> { Ready(T), Pending }
```

The executor calls `poll`. The future either finishes (`Ready(value)`) or says "not yet" (`Pending`). Before returning `Pending`, it must arrange a **wake-up** through `cx.waker()`, or nobody will ever poll it again.

```rust
impl Future for Sleep<'_> {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.clock.now() >= self.until {
            Poll::Ready(())
        } else {
            self.clock.request_wake(self.until);   // arm the timer
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}
```

```eng
`poll` + waker is **interrupt-driven I/O** in software. `Pending` = "go do something else". The waker = the interrupt that says "your data is ready, poll me again". When no task is ready, Embassy executes `wfi` and the core **sleeps**: async gives you low power for free.
```

---

# `Pin`, lightly

An `async fn` becomes a struct holding its local variables across `.await` points. Some of those locals can be **references into the same struct**:

```rust
async fn average() -> f32 {
    let buf = [0.0f32; 16];
    let window = &buf[..8];       // points into the future's own memory
    tick().await;                 // the future is paused here, holding `window`
    window.iter().sum::<f32>() / 8.0
}
```

If the future were **moved** in memory while paused, `window` would dangle. `Pin<&mut Self>` is a promise: **this value will not move again**. That's why `poll` takes `Pin<&mut Self>`.

- `std::pin::pin!(fut)` pins on the stack, `Box::pin(fut)` on the heap.
- Most types are `Unpin` (safe to move even when pinned); a plain struct like `Countdown { remaining: u32 }` can use `self.remaining` through the `Pin` as normal.
- You need `Pin` when **writing executors or combinators** by hand, rarely in application code.

---

# Concurrency: `join`, tasks and timeouts

```rust
// sequential: 1000 ms + 1000 ms = 2000 ms
blink(&led, &clock, 5, 100, 100).await;
let avg = read_sensor_avg(&sensor, &clock, 10, 100).await;

// concurrent: both progress, done after 1000 ms
let ((), avg) = join(
    blink(&led, &clock, 5, 100, 100),
    read_sensor_avg(&sensor, &clock, 10, 100),
).await;
```

- `join(a, b)` polls both futures, interleaving them at each `.await`, **on one thread**. No locks are needed because only one runs at a time.
- A **task** is a top-level future the executor schedules independently (`spawner.spawn(…)` in Embassy, `tokio::spawn`).
- A **timeout** is "race the work against a timer": `select(work, Timer::after_millis(500))` in Embassy. In the task you'll write it as a polling loop with a deadline.

Concurrency is not parallelism: the ESP32-C3 has **one core**, yet many tasks make progress.

---

# Streams, lightly

A `Future` produces **one** value. A **stream** produces **many** values over time: the async version of `Iterator`.

```rust
// the book uses trpl::StreamExt; Embassy has the same idea with channels:
while let Some(sample) = stream.next().await {
    filter.push(sample);
}

// Embassy: a channel receiver behaves like a stream of ADC blocks
loop {
    let block = ADC_CHANNEL.receive().await;    // pause until the ISR sends one
    process(&block);
}
```

std has no `Stream` trait yet (`AsyncIterator` is unstable), so libraries define their own. Typical streams: UART bytes, button presses, ADC DMA blocks, BLE notifications.

---

# Embassy: concurrency without an RTOS

```rust
#[embassy_executor::task]
async fn blink(mut led: Output<'static>) {
    loop {
        led.toggle();
        Timer::after_millis(500).await;        // the core sleeps, other tasks run
    }
}

#[embassy_executor::task]
async fn sample(mut adc: Adc<'static>) {
    let mut ticker = Ticker::every(Duration::from_millis(10));   // 100 Hz, no drift
    loop {
        let raw = adc.read().await;
        SAMPLES.send(raw).await;
        ticker.next().await;
    }
}

#[esp_rtos::main]   // esp-hal 1.0 + esp-rtos; older projects: #[esp_hal_embassy::main]
async fn main(spawner: Spawner) {
    let p = esp_hal::init(Default::default());
    spawner.spawn(blink(Output::new(p.GPIO8, Level::High, OutputConfig::default()))).unwrap();
    spawner.spawn(sample(/* … */)).unwrap();
}
```

- **No RTOS, one stack.** Each task's state is a `static` struct whose size is known at compile time.
- Task arguments must be `'static` (same rule as `thread::spawn`).
- Exact macro and HAL names move between esp-hal releases; the model (executor + tasks + timers) does not. Chapter 22 sets this up on your SuperMini, including the timer init lines this sketch leaves out.

---

# Recap

- `async fn` returns a lazy **future**; `.await` runs it and may pause the task.
- A future is a state machine with `poll() -> Poll<T>`; returning `Pending` must arrange a wake-up via `cx.waker()`.
- An **executor** polls futures; with timers it sleeps until the next deadline (Embassy: `wfi`).
- `join` runs futures concurrently on one thread; a timeout races work against a timer.
- `Pin` = "won't move", needed because async state machines may borrow from themselves.
- Embassy = tasks + timers + channels, one stack, no RTOS.

**Task:** with a provided mini-executor and virtual clock, write an async blinker, a periodic sensor average, two concurrent tasks with `join`, a wait-with-timeout, and a hand-written `Future`.
