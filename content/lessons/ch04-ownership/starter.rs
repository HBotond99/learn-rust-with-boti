//! Chapter 4.1 — Ownership & moves
//! Press Ctrl+Enter to compile and run the tests.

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

/// TODO 1: append `sample`; drop the oldest samples while len > capacity;
/// give the buffer back
pub fn push_sample(buffer: Vec<u16>, sample: u16, capacity: usize) -> Vec<u16> {
    todo!()
}

/// TODO 2: XOR of all bytes, plus the frame itself (ownership goes back)
pub fn frame_checksum(frame: Vec<u8>) -> (u8, Vec<u8>) {
    todo!()
}

/// TODO 3: [I0, II0, I1, II1, ...] -> (lead I, lead II); odd length: last goes to lead I
pub fn split_channels(interleaved: Vec<i16>) -> (Vec<i16>, Vec<i16>) {
    todo!()
}

/// TODO 4: toggle the pin `times` times and hand it back
pub fn blink(led: OutputPin, times: u32) -> OutputPin {
    todo!()
}

/// TODO 5: return the pin number; the pin is dropped (reset) exactly once
pub fn release(led: OutputPin) -> u8 {
    todo!()
}
