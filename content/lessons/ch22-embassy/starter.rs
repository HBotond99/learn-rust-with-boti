//! Chapter 22.3 — Embassy tasks (host-side model with a virtual clock)
//! Press Ctrl+Enter to compile and run the tests.

// ═══════════════════════════════════════════════════════════════════════════
//  PROVIDED: a tiny Embassy-like runtime with a VIRTUAL clock. Don't edit.
//  Scroll down to "YOUR CODE" for the TODOs.
//
//  Executor  – runs async tasks on one thread. When every task is waiting, it
//              jumps the clock straight to the earliest timer deadline
//              (like the chip sleeping until the next timer interrupt).
//  Timer     – Timer::at(t_ms) / Timer::after_ms(ms), like embassy_time::Timer
//  Channel   – bounded FIFO between tasks, like embassy_sync::channel::Channel
//  ButtonPin – a scripted GPIO input with async wait_for_falling_edge()
// ═══════════════════════════════════════════════════════════════════════════

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

thread_local! {
    static NOW_MS: Cell<u64> = const { Cell::new(0) };
    static NEXT_DEADLINE: Cell<Option<u64>> = const { Cell::new(None) };
    static PROGRESS: Cell<bool> = const { Cell::new(false) };
}

/// Current virtual time in milliseconds (like `Instant::now()`).
pub fn now_ms() -> u64 {
    NOW_MS.with(|n| n.get())
}

/// Pretend this task keeps the CPU busy for `ms` (a slow computation or a
/// blocking driver call). Time passes, and no other task can run meanwhile.
pub fn simulate_cpu_work(ms: u64) {
    NOW_MS.with(|n| n.set(n.get() + ms));
}

/// A future that completes once the virtual clock reaches `deadline_ms`.
pub struct Timer {
    deadline_ms: u64,
}

impl Timer {
    /// Fire at an absolute time.
    pub fn at(deadline_ms: u64) -> Timer {
        Timer { deadline_ms }
    }
    /// Fire `ms` after now.
    pub fn after_ms(ms: u64) -> Timer {
        Timer { deadline_ms: now_ms() + ms }
    }
}

impl Future for Timer {
    type Output = ();
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        if now_ms() >= self.deadline_ms {
            Poll::Ready(())
        } else {
            let d = self.deadline_ms;
            NEXT_DEADLINE.with(|n| n.set(Some(n.get().map_or(d, |x| x.min(d)))));
            Poll::Pending
        }
    }
}

/// Bounded FIFO channel between tasks. Share it with `Rc::clone`.
pub struct Channel<T> {
    queue: RefCell<VecDeque<T>>,
    capacity: usize,
}

impl<T> Channel<T> {
    pub fn new(capacity: usize) -> Rc<Channel<T>> {
        Rc::new(Channel { queue: RefCell::new(VecDeque::new()), capacity: capacity.max(1) })
    }
    /// Err(value) if the channel is full.
    pub fn try_send(&self, value: T) -> Result<(), T> {
        let mut q = self.queue.borrow_mut();
        if q.len() >= self.capacity {
            return Err(value);
        }
        q.push_back(value);
        PROGRESS.with(|p| p.set(true));
        Ok(())
    }
    /// Wait until there is room, then send.
    pub async fn send(&self, value: T) {
        let mut slot = Some(value);
        poll_fn(|_| match self.try_send(slot.take().expect("polled after completion")) {
            Ok(()) => Poll::Ready(()),
            Err(v) => {
                slot = Some(v);
                Poll::Pending
            }
        })
        .await
    }
    pub fn try_receive(&self) -> Option<T> {
        let v = self.queue.borrow_mut().pop_front();
        if v.is_some() {
            PROGRESS.with(|p| p.set(true));
        }
        v
    }
    /// Wait until a value is available.
    pub async fn receive(&self) -> T {
        poll_fn(|_| match self.try_receive() {
            Some(v) => Poll::Ready(v),
            None => Poll::Pending,
        })
        .await
    }
    pub fn len(&self) -> usize {
        self.queue.borrow().len()
    }
}

/// A GPIO input driven by a script of (time_ms, level) changes. `true` = high.
/// With a pull-up, a pressed button reads LOW.
#[derive(Clone)]
pub struct ButtonPin {
    initial: bool,
    changes: Rc<Vec<(u64, bool)>>,
}

impl ButtonPin {
    /// `changes` must be sorted by time.
    pub fn new(initial_level: bool, changes: &[(u64, bool)]) -> ButtonPin {
        ButtonPin { initial: initial_level, changes: Rc::new(changes.to_vec()) }
    }
    /// Level at time `t_ms` (a change at exactly `t_ms` has already happened).
    pub fn level_at(&self, t_ms: u64) -> bool {
        let mut level = self.initial;
        for &(t, l) in self.changes.iter() {
            if t <= t_ms {
                level = l;
            }
        }
        level
    }
    pub fn is_high(&self) -> bool {
        self.level_at(now_ms())
    }
    pub fn is_low(&self) -> bool {
        !self.is_high()
    }
    fn next_edge_after(&self, t_ms: u64, to_level: bool) -> Option<u64> {
        let mut prev = self.initial;
        for &(t, l) in self.changes.iter() {
            if t > t_ms && prev != to_level && l == to_level {
                return Some(t);
            }
            prev = l;
        }
        None
    }
    /// Wait for the next high → low transition after now (waits forever if none).
    pub async fn wait_for_falling_edge(&self) {
        match self.next_edge_after(now_ms(), false) {
            Some(t) => Timer::at(t).await,
            None => std::future::pending::<()>().await,
        }
    }
    /// Wait for the next low → high transition after now (waits forever if none).
    pub async fn wait_for_rising_edge(&self) {
        match self.next_edge_after(now_ms(), true) {
            Some(t) => Timer::at(t).await,
            None => std::future::pending::<()>().await,
        }
    }
}

/// Single-threaded executor over the virtual clock.
pub struct Executor {
    tasks: Vec<Option<Pin<Box<dyn Future<Output = ()>>>>>,
}

impl Executor {
    /// A new executor resets the virtual clock to 0 ms.
    pub fn new() -> Executor {
        NOW_MS.with(|n| n.set(0));
        Executor { tasks: Vec::new() }
    }

    /// Like `spawner.spawn(task(...))`.
    pub fn spawn(&mut self, task: impl Future<Output = ()> + 'static) {
        self.tasks.push(Some(Box::pin(task)));
    }

    /// Run all tasks until the clock would pass `end_ms`, or nothing can ever run again.
    pub fn run_until(&mut self, end_ms: u64) {
        let mut cx = Context::from_waker(Waker::noop());
        let mut spins = 0u32;
        loop {
            NEXT_DEADLINE.with(|n| n.set(None));
            PROGRESS.with(|p| p.set(false));
            for slot in self.tasks.iter_mut() {
                if let Some(task) = slot {
                    if task.as_mut().poll(&mut cx).is_ready() {
                        *slot = None;
                        PROGRESS.with(|p| p.set(true));
                    }
                }
            }
            if now_ms() > end_ms {
                break;
            }
            if PROGRESS.with(|p| p.get()) {
                spins += 1;
                assert!(spins < 100_000, "tasks keep busy without time passing (missing .await?)");
                continue; // something changed at this instant: poll everyone again
            }
            spins = 0;
            match NEXT_DEADLINE.with(|n| n.get()) {
                Some(t) if t <= end_ms => NOW_MS.with(|n| n.set(n.get().max(t))),
                _ => break, // nothing scheduled before end_ms
            }
        }
    }
}

impl Default for Executor {
    fn default() -> Self {
        Executor::new()
    }
}

/// One ADC reading with its timestamp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub t_ms: u64,
    pub value: u16,
}

// ═══════════════════════════════════════════════════════════════════════════
//  YOUR CODE
// ═══════════════════════════════════════════════════════════════════════════

/// TODO 1: a drift-free periodic timer, like `embassy_time::Ticker`.
/// The first tick is one period after creation; each tick is exactly one period
/// after the previous *scheduled* tick, no matter how late the task was.
pub struct Ticker {
    period_ms: u64,
    next_ms: u64,
}

impl Ticker {
    /// period 0 counts as 1 ms
    pub fn every_ms(period_ms: u64) -> Ticker {
        todo!()
    }

    /// wait until the next scheduled tick (return at once if it is already past)
    pub async fn next(&mut self) {
        todo!()
    }
}

/// TODO 2: take `count` samples, one per `period_ms` tick. Timestamp with now_ms()
/// right after the tick, then call `read_adc()`, then send the Sample into `out`.
pub async fn sample_task(
    period_ms: u64,
    count: usize,
    mut read_adc: impl FnMut() -> u16,
    out: Rc<Channel<Sample>>,
) {
    todo!()
}

/// TODO 3: receive `count` samples; for each, push (t_ms, mean of the last `window`
/// values, fewer at the start) onto `out`. window 0 counts as 1.
pub async fn averager_task(
    input: Rc<Channel<Sample>>,
    window: usize,
    count: usize,
    out: Rc<RefCell<Vec<(u64, f32)>>>,
) {
    todo!()
}

/// TODO 4: forever: wait for a falling edge, remember the time, wait `debounce_ms`;
/// if the button is still low, send the remembered time into `presses` and then
/// wait for the rising edge (release) before looking for the next press.
pub async fn button_task(button: ButtonPin, debounce_ms: u64, presses: Rc<Channel<u64>>) {
    todo!()
}
