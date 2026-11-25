
use std::sync::atomic::{AtomicU32, Ordering};

// ---------------------------------------------------------------------------
// Provided: a simulated GPIO output pin. Read it, don't change it.
// (Structs come in chapter 5, `impl Drop` in chapter 15. For now: a pin is a
// value with a number and a level, and it resets itself when dropped.)
// ---------------------------------------------------------------------------

/// How many pins have been reset by `Drop` so far (the tests read this).
pub static PINS_RESET: AtomicU32 = AtomicU32::new(0);

/// A GPIO output. Not `Copy`, not `Clone`: there is one value per physical pin.
pub struct OutputPin {
    number: u8,
    high: bool,
    toggles: u32,
}

impl OutputPin {
    /// In a real HAL you get pins from `esp_hal::init()`, once. Here: for simulation.
    pub fn new(number: u8) -> OutputPin {
        OutputPin { number, high: false, toggles: 0 }
    }
    pub fn number(&self) -> u8 {
        self.number
    }
    pub fn is_high(&self) -> bool {
        self.high
    }
    pub fn toggles(&self) -> u32 {
        self.toggles
    }
    pub fn toggle(&mut self) {
        self.high = !self.high;
        self.toggles += 1;
    }
}

impl Drop for OutputPin {
    fn drop(&mut self) {
        self.high = false; // safe state: LED / heater off
        PINS_RESET.fetch_add(1, Ordering::SeqCst);
    }
}

// ---------------------------------------------------------------------------
// Your code
// ---------------------------------------------------------------------------

pub fn push_sample(mut buffer: Vec<u16>, sample: u16, capacity: usize) -> Vec<u16> {
    buffer.push(sample);
    while buffer.len() > capacity {
        buffer.remove(0);
    }
    buffer
}

pub fn frame_checksum(frame: Vec<u8>) -> (u8, Vec<u8>) {
    let mut sum = 0u8;
    for b in &frame {
        sum ^= *b;
    }
    (sum, frame)
}

pub fn split_channels(interleaved: Vec<i16>) -> (Vec<i16>, Vec<i16>) {
    let mut lead_i = Vec::new();
    let mut lead_ii = Vec::new();
    for (i, s) in interleaved.into_iter().enumerate() {
        if i % 2 == 0 {
            lead_i.push(s);
        } else {
            lead_ii.push(s);
        }
    }
    (lead_i, lead_ii)
}

pub fn blink(mut led: OutputPin, times: u32) -> OutputPin {
    for _ in 0..times {
        led.toggle();
    }
    led
}

pub fn release(led: OutputPin) -> u8 {
    let n = led.number();
    drop(led);
    n
}
