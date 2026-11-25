# Why async firmware?

A real device does several things at once: sample a sensor at 100 Hz, debounce a button, blink a status LED, talk over serial. With a **super-loop** you have two bad options:

- **Blocking delays** (`delay_millis(500)`): simple, but while one job waits, all the others freeze.
- **Hand-written state machines** (`Blinker::tick(dt)` from the blinky lesson, for every job): responsive, but you write all the bookkeeping yourself, and it gets hard to read quickly.

**Async** gives you the second option with the code shape of the first. You write straight-line code with `.await`, and the compiler turns each `async fn` into exactly the state machine you would have written. An **executor** polls the tasks that are ready and, when none is, puts the CPU to sleep (`wfi`) until the next interrupt.

```why
Each Embassy task is a fixed-size state machine, sized at compile time: **no heap, no per-task stack, no RTOS**. Ten tasks cost a few hundred bytes of RAM, not ten stacks. And sleeping whenever nothing is ready is an easy power saving on a battery device.
```

```book
[17 Fundamentals of Asynchronous Programming](https://doc.rust-lang.org/book/ch17-00-async-await.html) · [The Embassy Book](https://embassy.dev/book/)
```

---

# Setting up Embassy on the C3

```rust
#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::{gpio::{Level, Output, OutputConfig}, timer::timg::TimerGroup};

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    // Embassy's time driver needs a hardware timer (and, on RISC-V, a software interrupt).
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    let sw_int = esp_hal::interrupt::software::SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
    esp_rtos::start(timg0.timer0, sw_int.software_interrupt0);

    let led = Output::new(peripherals.GPIO8, Level::High, OutputConfig::default());
    spawner.spawn(blink(led)).unwrap();

    loop {
        Timer::after(Duration::from_secs(1)).await;
    }
}
```

**Version note.** This follows esp-hal **1.0** with **`esp-rtos`** (feature `embassy`), which replaced the separate `esp-hal-embassy` crate in late 2025. Older projects (and many tutorials) use `#[esp_hal_embassy::main]` and `esp_hal_embassy::init(timg0.timer0)` instead. The idea is the same: give Embassy a hardware timer, then use the executor. Generate the project with `esp-generate --chip esp32c3` and tick the Embassy option, then **copy the init lines from the generated `main.rs`**. They are the part that changes most between versions.

---

# Tasks

```rust
#[embassy_executor::task]
async fn blink(mut led: Output<'static>) {
    loop {
        led.set_low();                         // on (active-low)
        Timer::after_millis(100).await;        // yields: other tasks run meanwhile
        led.set_high();
        Timer::after_millis(900).await;
    }
}
```

- `#[embassy_executor::task]` reserves **static memory** for the task's state machine. That's why task arguments must be `'static` (owned peripherals, `&'static` references), and why task functions **can't be generic**.
- One task function = one instance by default. To run the same task several times (two motors), use `#[embassy_executor::task(pool_size = 2)]`.
- `spawner.spawn(blink(led))` fails if the pool is full. (In embassy-executor 0.9+ the call shape is `spawner.spawn(blink(led).unwrap())`, so the unwrap moved; follow the template.)
- `.await` is the only place a task gives up the CPU. A long computation with no `.await` blocks every other task, exactly like a blocking delay.

```eng
That's **cooperative multitasking**: no preemption, so no data races between tasks on the same executor, and no locks needed for data only they share. For hard-real-time work, keep it in an interrupt or a higher-priority executor (`InterruptExecutor`).
```

---

# `Timer` vs. `Ticker`: fixed-rate loops

```rust
// ❌ drifts: the period is 10 ms + however long the work took
loop {
    let x = read_sensor();
    control(x);                                  // takes 3 ms
    Timer::after_millis(10).await;
}

// ✅ fixed rate: deadlines are 10, 20, 30 … ms, no matter how long the work takes
let mut ticker = Ticker::every(Duration::from_millis(10));
loop {
    ticker.next().await;
    let x = read_sensor();
    control(x);
}
```

`Ticker` remembers the **next deadline** and adds the period to it, instead of adding the period to *now*. If you overrun once, the next tick fires immediately and the grid stays put.

```visual
{ "type": "plot", "title": "100 Hz loop with 3 ms of work: lateness of each cycle", "xLabel": "cycle #", "yLabel": "ms late", "series": [ { "name": "Ticker", "data": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0] }, { "name": "Timer::after in a loop", "data": [0,3,6,9,12,15,18,21,24,27,30,33,36,39,42,45,48,51,54,57] } ] }
```

```why
A digital controller or filter assumes a constant sample period `Ts`. If the real period is 13 ms instead of 10, a PID's integral and derivative terms are off by 30 %, and an IIR filter's cutoff moves. **Fixed-rate sampling is part of the maths, not a detail.**
```

---

# Waiting for a button without polling

```rust
use esp_hal::gpio::{Input, InputConfig, Pull};

#[embassy_executor::task]
async fn button_task(mut button: Input<'static>) {
    loop {
        button.wait_for_falling_edge().await;      // sleeps until the GPIO interrupt
        let pressed_at = Instant::now();
        Timer::after_millis(20).await;             // let the contacts stop bouncing
        if button.is_low() {
            PRESSES.send(pressed_at).await;        // to whoever cares
            button.wait_for_rising_edge().await;   // one press = one event
        }
    }
}

// in main:
let boot = Input::new(peripherals.GPIO9, InputConfig::default().with_pull(Pull::Up));
spawner.spawn(button_task(boot)).unwrap();
```

A mechanical contact bounces for 1–10 ms, so one press produces several edges. Waiting 20 ms and checking again rejects the bounce *and* short EMI glitches. The task costs zero CPU while waiting: `wait_for_falling_edge` arms the pin's edge interrupt, and the executor sleeps until it fires.

---

# Talking between tasks: `Channel` and `Signal`

```rust
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel, signal::Signal};

// every value matters → queue (here: up to 8 samples)
static SAMPLES: Channel<CriticalSectionRawMutex, Sample, 8> = Channel::new();
// only the latest value matters → overwrite
static SETPOINT: Signal<CriticalSectionRawMutex, f32> = Signal::new();

#[embassy_executor::task]
async fn sampler(mut adc: AdcReader) {
    let mut ticker = Ticker::every(Duration::from_millis(10));
    loop {
        ticker.next().await;
        SAMPLES.send(Sample { t: Instant::now(), value: adc.read() }).await; // waits if full
    }
}

#[embassy_executor::task]
async fn filter() {
    loop {
        let s = SAMPLES.receive().await;         // sleeps until a sample arrives
        SETPOINT.signal(smooth(s.value));
    }
}
```

- `Channel`: a bounded FIFO. A full channel makes `send` **wait**, which is natural back-pressure.
- `Signal`: a single slot. A new value overwrites an unread one. Good for "current setpoint" or "latest temperature".
- `CriticalSectionRawMutex` makes them safe to use from interrupts and other cores too. Plain `static`s with interior mutability, no `unsafe` in your code.

---

# What the task gives you

The task can't run Embassy (no crates, and no board in the test runner), so the starter includes a **small model of it** at the top of the file. It's about 200 lines, and you don't need to edit it:

| model (in the starter) | real thing |
|---|---|
| `Executor::spawn`, `run_until` | `Spawner::spawn`, the executor's main loop |
| `Timer::at`, `Timer::after_ms` | `embassy_time::Timer` |
| `now_ms()` | `embassy_time::Instant::now()` |
| `Channel::new(n)`, `send().await`, `receive().await` | `embassy_sync::channel::Channel` |
| `ButtonPin::wait_for_falling_edge().await` | `Input::wait_for_falling_edge` |
| `simulate_cpu_work(ms)` | a busy computation with no `.await` |

Time is **virtual**. When every task is waiting, the executor jumps the clock straight to the next timer deadline, like the chip sleeping until the next timer interrupt. So the tests can check timing to the exact millisecond, run 5 simulated seconds in microseconds, and never flake.

---

# Recap

- Async = straight-line code that the compiler turns into state machines; the executor sleeps when nothing is ready.
- C3 setup (esp-hal 1.0): `esp_rtos::start(timer, sw_int)` + `#[esp_rtos::main]` (older: `esp_hal_embassy`). Copy the init from `esp-generate`.
- `#[embassy_executor::task]`: static, non-generic, `'static` arguments; `.await` is the only yield point.
- `Ticker` for fixed-rate loops (deadline += period), not `Timer::after` in a loop.
- `wait_for_falling_edge().await` + a 20 ms re-check debounces a button for zero CPU.
- `Channel` = queue with back-pressure; `Signal` = latest value only.

**Task:** write a drift-free `Ticker`, a sampler task, an averaging task fed through a channel, and a button-debounce task. The tests run them on a virtual clock and check every timestamp.
