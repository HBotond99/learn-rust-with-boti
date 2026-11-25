//! Chapter 22.1 — no_std, esp-hal & blinky (host-side logic)
//! Press Ctrl+Enter to compile and run the tests.

/// A digital output pin. On the board, esp-hal's `Output` would implement this.
pub trait Pin {
    fn set_high(&mut self);
    fn set_low(&mut self);
    fn is_set_high(&self) -> bool;
}

/// A fake pin that records every write.
#[derive(Debug, Default)]
pub struct MockPin {
    pub level: bool,
    pub log: Vec<bool>,
}

impl MockPin {
    pub fn new() -> Self {
        MockPin { level: false, log: Vec::new() }
    }
}

/// TODO 1: set the level and push it onto `self.log` on every write
impl Pin for MockPin {
    fn set_high(&mut self) {
        todo!()
    }
    fn set_low(&mut self) {
        todo!()
    }
    fn is_set_high(&self) -> bool {
        todo!()
    }
}

/// An LED wired from 3V3 into the pin: logical "on" = physical LOW.
pub struct ActiveLow<P: Pin> {
    inner: P,
}

impl<P: Pin> ActiveLow<P> {
    pub fn new(inner: P) -> Self {
        ActiveLow { inner }
    }
    pub fn into_inner(self) -> P {
        self.inner
    }
}

/// TODO 2: invert every operation
impl<P: Pin> Pin for ActiveLow<P> {
    fn set_high(&mut self) {
        todo!()
    }
    fn set_low(&mut self) {
        todo!()
    }
    fn is_set_high(&self) -> bool {
        todo!()
    }
}

/// TODO 3: double blink, period 1000 ms: on for 0..100 and 200..300 ms of each period
pub fn heartbeat_pattern(t_ms: u32) -> bool {
    todo!()
}

/// TODO 4: non-blocking blinker, advanced by `tick(elapsed_ms)`
pub struct Blinker<P: Pin> {
    pin: P,
    on_ms: u32,
    off_ms: u32,
    on: bool,
    remaining_ms: u32,
}

impl<P: Pin> Blinker<P> {
    /// switch the pin on and start the on-phase (0 ms durations count as 1 ms)
    pub fn new(pin: P, on_ms: u32, off_ms: u32) -> Self {
        todo!()
    }

    /// advance time, toggling the pin at every phase boundary; carry leftover time over
    pub fn tick(&mut self, elapsed_ms: u32) {
        todo!()
    }

    pub fn is_on(&self) -> bool {
        todo!()
    }

    pub fn pin(&self) -> &P {
        todo!()
    }
}
