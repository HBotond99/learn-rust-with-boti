# Task: an async blinker and sensor on a mini-Embassy

The top of `starter.rs` is a **given** runtime. Read it, but don't change it:

| item | what it does |
|---|---|
| `Clock` | virtual time in ms. `clock.now()`, and `clock.sleep(ms)` returns a future (like `Timer::after_millis`). Time jumps forward only when every task is waiting. |
| `block_on(&clock, fut)` | the executor: polls `fut` until it is ready and returns its output |
| `join(a, b).await` | runs two futures concurrently, returns `(a_out, b_out)` |
| `Led` | mock LED: `led.set(at_ms, on)` records an edge |
| `Sensor` | mock sensor: `sensor.read(&clock)` returns a value that depends on the virtual time |

Because the clock is virtual, the tests run instantly and every timestamp is exact.

## 1 · `async fn blink(led, clock, times, on_ms, off_ms)`
Repeat `times` times: `led.set(clock.now(), true)`, wait `on_ms`, `led.set(clock.now(), false)`, wait `off_ms`. `times = 0` does nothing.

## 2 · `async fn read_sensor_avg(sensor, clock, n, period_ms) -> f32`
Repeat `n` times: read the sensor, then wait `period_ms`. Return the average of the readings. With `n = 0`, return `0.0` immediately (no reads, no waiting).

## 3 · `async fn blink_while_sampling(led, sensor, clock) -> f32`
Run `blink(led, clock, 5, 100, 100)` and `read_sensor_avg(sensor, clock, 10, 100)` **concurrently** with `join`, and return the average. Both take 1000 ms, so the whole thing must end at **t = 1000 ms**, not 2000.

## 4 · `async fn wait_for_level(sensor, clock, threshold, poll_ms, timeout_ms) -> Option<u64>`
Poll a sensor until its value reaches a level, for example "wait until the cuff pressure reaches 180 mmHg":
- remember the start time; read the sensor immediately
- if the reading is `>= threshold`, return `Some(clock.now())`
- otherwise, if sleeping another `poll_ms` would take the elapsed time **past** `timeout_ms`, return `None`
- otherwise sleep `poll_ms` and read again

So the reads happen at elapsed times 0, `poll_ms`, 2·`poll_ms`, … up to and including `timeout_ms`.

## 5 · `impl Future for Countdown`
A hand-written future, like a `yield_now()`. `Countdown::new(n)` returns `Poll::Pending` on the first `n` polls and `Poll::Ready(())` after that. **Before every `Pending`, call `cx.waker().wake_by_ref()`**: that's the contract that tells the executor to poll again. The test checks it with a counting waker.

```hint
For 1 and 2, a sleep is just `clock.sleep(on_ms).await;`. Forgetting `.await` is a classic bug: the future is created and dropped without ever running, and the compiler warns "unused implementer of `Future` that must be used".
```

```hint
For 3:

    let ((), avg) = join(
        blink(led, clock, 5, 100, 100),
        read_sensor_avg(sensor, clock, 10, 100),
    ).await;

Awaiting the two calls one after the other compiles too, but takes 2000 ms.
```

```hint
For 4, a `loop` with two `return`s. The timeout check is `clock.now() - start + poll_ms > timeout_ms`.
```

```hint
For 5, `Countdown` holds only a `u32`, so it is `Unpin` and you can use the field through the `Pin` directly. Make the receiver mutable: `fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>)`, then `self.remaining -= 1;`.
```
