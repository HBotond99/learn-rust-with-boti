//! Chapter 10.2 — Traits: the embedded-hal contract
//! Press Ctrl+Enter to compile and run the tests.

/// A digital output, like `embedded_hal::digital::OutputPin` (without the error type)
pub trait OutputPin {
    fn set_high(&mut self);
    fn set_low(&mut self);

    /// TODO 2: default method: true -> set_high(), false -> set_low()
    fn set_state(&mut self, high: bool) {
        todo!()
    }
}

/// A blocking delay, like `embedded_hal::delay::DelayNs::delay_ms`
pub trait DelayMs {
    fn delay_ms(&mut self, ms: u32);
}

/// A software model of an LED
#[derive(Debug)]
pub struct LedPin {
    pub is_high: bool,
    pub rising_edges: u32,
}

impl LedPin {
    pub fn new() -> Self {
        LedPin { is_high: false, rising_edges: 0 }
    }
}

/// TODO 1: set_high counts a rising edge only on a low -> high transition
impl OutputPin for LedPin {
    fn set_high(&mut self) {
        todo!()
    }
    fn set_low(&mut self) {
        todo!()
    }
}

/// TODO 3: high, wait width_ms, low
pub fn pulse(pin: &mut impl OutputPin, delay: &mut impl DelayMs, width_ms: u32) {
    todo!()
}

/// A driver that works with ANY pin and ANY delay
pub struct Blinker<P: OutputPin, D: DelayMs> {
    pin: P,
    delay: D,
}

impl<P: OutputPin, D: DelayMs> Blinker<P, D> {
    /// TODO 4a
    pub fn new(pin: P, delay: D) -> Self {
        todo!()
    }

    /// TODO 4b: `times` × (high, on_ms, low, off_ms)
    pub fn blink(&mut self, times: u32, on_ms: u32, off_ms: u32) {
        todo!()
    }

    /// TODO 4c: hand the pin and the delay back
    pub fn release(self) -> (P, D) {
        todo!()
    }
}

/// A step/direction stepper motor driver (A4988, DRV8825, TMC2209 style)
pub struct StepperDriver<S, R, D>
where
    S: OutputPin,
    R: OutputPin,
    D: DelayMs,
{
    step: S,
    dir: R,
    delay: D,
    position: i32,
}

impl<S, R, D> StepperDriver<S, R, D>
where
    S: OutputPin,
    R: OutputPin,
    D: DelayMs,
{
    /// TODO 5a: position starts at 0
    pub fn new(step: S, dir: R, delay: D) -> Self {
        todo!()
    }

    /// TODO 5b: 0 -> nothing; else set dir, then |steps| × (pulse, wait), update position
    pub fn move_steps(&mut self, steps: i32, half_period_ms: u32) {
        todo!()
    }

    /// TODO 5c
    pub fn position(&self) -> i32 {
        todo!()
    }
}

/// Adapter for an LED wired to VCC: it lights up when the pin is LOW
pub struct ActiveLow<P: OutputPin> {
    inner: P,
}

/// TODO 6: invert: set_high drives the inner pin low, set_low drives it high
impl<P: OutputPin> OutputPin for ActiveLow<P> {
    fn set_high(&mut self) {
        todo!()
    }
    fn set_low(&mut self) {
        todo!()
    }
}

/// Already done: the caller only knows "some OutputPin"
pub fn active_low<P: OutputPin>(pin: P) -> impl OutputPin {
    ActiveLow { inner: pin }
}
