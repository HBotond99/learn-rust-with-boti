//! Chapter 17 — Futures, async/await, tasks and timers

use std::cell::{Cell, RefCell};
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// ======================================================================
// GIVEN: a tiny single-threaded runtime with a virtual clock.
// ======================================================================

/// Virtual milliseconds. Time only moves when every task is waiting on a timer.
pub struct Clock {
    now: Cell<u64>,
    next_wake: Cell<Option<u64>>,
}

impl Clock {
    pub fn new() -> Self {
        Clock { now: Cell::new(0), next_wake: Cell::new(None) }
    }

    /// Current virtual time in ms.
    pub fn now(&self) -> u64 {
        self.now.get()
    }

    /// Like `embassy_time::Timer::after_millis(ms)`: a future that completes `ms` later.
    pub fn sleep(&self, ms: u64) -> Sleep<'_> {
        Sleep { clock: self, until: self.now() + ms }
    }

    fn request_wake(&self, at: u64) {
        let next = match self.next_wake.get() {
            Some(t) if t <= at => t,
            _ => at,
        };
        self.next_wake.set(Some(next));
    }
}

/// The future returned by `Clock::sleep`.
pub struct Sleep<'a> {
    clock: &'a Clock,
    until: u64,
}

impl Future for Sleep<'_> {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.clock.now() >= self.until {
            Poll::Ready(())
        } else {
            self.clock.request_wake(self.until);
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// The executor: poll the future; when it is pending, jump the clock to the
/// earliest requested timer and poll again.
pub fn block_on<F: Future>(clock: &Clock, fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    for _ in 0..1_000_000 {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        if let Some(t) = clock.next_wake.take() {
            if t > clock.now.get() {
                clock.now.set(t);
            }
        }
    }
    panic!("executor stalled: the future was still pending after 1 000 000 polls");
}

/// Run two futures concurrently on the same task; finish when both are done.
pub async fn join<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let mut a = pin!(a);
    let mut b = pin!(b);
    let mut ra = None;
    let mut rb = None;
    poll_fn(move |cx| {
        if ra.is_none() {
            if let Poll::Ready(v) = a.as_mut().poll(cx) {
                ra = Some(v);
            }
        }
        if rb.is_none() {
            if let Poll::Ready(v) = b.as_mut().poll(cx) {
                rb = Some(v);
            }
        }
        if ra.is_some() && rb.is_some() {
            Poll::Ready((ra.take().unwrap(), rb.take().unwrap()))
        } else {
            Poll::Pending
        }
    })
    .await
}

/// A mock LED that records every change with its timestamp.
pub struct Led {
    events: RefCell<Vec<(u64, bool)>>,
}

impl Led {
    pub fn new() -> Self {
        Led { events: RefCell::new(Vec::new()) }
    }
    pub fn set(&self, at_ms: u64, on: bool) {
        self.events.borrow_mut().push((at_ms, on));
    }
    pub fn events(&self) -> Vec<(u64, bool)> {
        self.events.borrow().clone()
    }
}

/// A mock sensor whose value is a function of virtual time.
pub struct Sensor {
    signal: fn(u64) -> f32,
    reads: Cell<u32>,
}

impl Sensor {
    pub fn new(signal: fn(u64) -> f32) -> Self {
        Sensor { signal, reads: Cell::new(0) }
    }
    pub fn read(&self, clock: &Clock) -> f32 {
        self.reads.set(self.reads.get() + 1);
        (self.signal)(clock.now())
    }
    pub fn reads(&self) -> u32 {
        self.reads.get()
    }
}

// ======================================================================
// YOUR CODE
// ======================================================================

pub async fn blink(led: &Led, clock: &Clock, times: u32, on_ms: u64, off_ms: u64) {
    for _ in 0..times {
        led.set(clock.now(), true);
        clock.sleep(on_ms).await;
        led.set(clock.now(), false);
        clock.sleep(off_ms).await;
    }
}

pub async fn read_sensor_avg(sensor: &Sensor, clock: &Clock, n: u32, period_ms: u64) -> f32 {
    if n == 0 {
        return 0.0;
    }
    let mut sum = 0.0;
    for _ in 0..n {
        sum += sensor.read(clock);
        clock.sleep(period_ms).await;
    }
    sum / n as f32
}

pub async fn blink_while_sampling(led: &Led, sensor: &Sensor, clock: &Clock) -> f32 {
    let (_, avg) = join(blink(led, clock, 5, 100, 100), read_sensor_avg(sensor, clock, 10, 100)).await;
    avg
}

pub async fn wait_for_level(
    sensor: &Sensor,
    clock: &Clock,
    threshold: f32,
    poll_ms: u64,
    timeout_ms: u64,
) -> Option<u64> {
    let start = clock.now();
    loop {
        if sensor.read(clock) >= threshold {
            return Some(clock.now());
        }
        if clock.now() - start + poll_ms > timeout_ms {
            return None;
        }
        clock.sleep(poll_ms).await;
    }
}

pub struct Countdown {
    remaining: u32,
}

impl Countdown {
    pub fn new(polls: u32) -> Self {
        Countdown { remaining: polls }
    }
}

impl Future for Countdown {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.remaining == 0 {
            Poll::Ready(())
        } else {
            self.remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}
