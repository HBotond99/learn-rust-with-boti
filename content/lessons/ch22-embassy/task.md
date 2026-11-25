# Task: sampler, filter and button as async tasks

The top of the starter is a small **provided runtime** with a virtual clock: `Executor`, `Timer`, `Channel`, `ButtonPin`, `now_ms()`, `simulate_cpu_work()` and `Sample`. Read the doc comments, but don't edit that part. Your code goes below the "YOUR CODE" line.

## 1 · `Ticker`
- `Ticker::every_ms(period_ms)`: the first tick is due at `now_ms() + period_ms`. Treat a period of `0` as `1`.
- `async fn next(&mut self)`: wait until the next due time (`Timer::at(...)`), then move the due time forward by **one period from the previous due time**, not from `now_ms()`. If the due time is already past, `next()` returns immediately.

Example (10 ms): ticks at 10, 20, 30 ms even if each cycle does 3 ms of work. If the task overruns to 25 ms, the 20 ms tick returns at once (at 25), and the next one is at 30.

## 2 · `sample_task(period_ms, count, read_adc, out)`
Take `count` samples with a `Ticker`. For each tick: record `t_ms = now_ms()` **before** calling `read_adc()` (the read may be slow), then `out.send(Sample { t_ms, value }).await`. Return after `count` samples.

## 3 · `averager_task(input, window, count, out)`
Receive `count` samples from `input`. After each, push `(sample.t_ms, mean)` onto `out` (a `Rc<RefCell<Vec<_>>>`), where `mean` is the average of the last `window` values, or of all values so far while fewer have arrived. A `window` of `0` counts as `1`.

## 4 · `button_task(button, debounce_ms, presses)`
Loop forever:
1. `button.wait_for_falling_edge().await`, then remember `t = now_ms()`
2. `Timer::after_ms(debounce_ms).await`
3. If `button.is_low()` it was a real press: `presses.send(t).await`, then `button.wait_for_rising_edge().await` so a held button counts only once. Otherwise it was bounce or a glitch: go back to 1.

```hint
For 1, the struct already has `period_ms` and `next_ms`. `next` is two lines:

    Timer::at(self.next_ms).await;
    self.next_ms += self.period_ms;
```

```hint
For 2, create the `Ticker` inside the task (so its first tick is one period after the task starts), then `for _ in 0..count { … }`. `read_adc` is an `FnMut`, so the parameter is declared `mut read_adc` and you call it as `read_adc()`.
```

```hint
For 3, a `VecDeque<u16>` makes a good sliding window: `push_back` the new value, `pop_front` when it holds more than `window`. Sum in `u32` so the values can't overflow, then divide as `f32`. Write the result with `out.borrow_mut().push((t, mean))`.
```

```hint
Every `.await` is a place where other tasks run. Forgetting one (calling `presses.send(t)` without `.await`) creates a future and drops it, so nothing is sent. The compiler warns with "unused implementer of `Future` that must be used".
```
