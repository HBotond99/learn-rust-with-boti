//! Chapter 20.1 — unsafe & memory-mapped registers
//! Press Ctrl+Enter to compile and run the tests.

use core::ptr;

/// One 32-bit memory-mapped register.
#[derive(Debug, Clone, Copy)]
pub struct Reg {
    ptr: *mut u32,
}

impl Reg {
    /// TODO 1: store the pointer.
    ///
    /// # Safety
    /// `ptr` must be non-null, 4-byte aligned and valid for volatile reads and
    /// writes for as long as this `Reg` (or any copy of it) is used.
    pub unsafe fn new(ptr: *mut u32) -> Reg {
        todo!()
    }

    /// TODO 1: volatile read (`ptr::read_volatile`) inside an `unsafe` block
    /// with a `// SAFETY:` comment.
    pub fn read(&self) -> u32 {
        todo!()
    }

    /// TODO 1: volatile write (`ptr::write_volatile`).
    pub fn write(&self, value: u32) {
        todo!()
    }

    /// TODO 1: read, apply `f`, write the result back.
    pub fn modify(&self, f: impl FnOnce(u32) -> u32) {
        todo!()
    }
}

/// TODO 2: write `value` into the bit field selected by `mask`
/// (e.g. mask 0xF00, value 5 → bits 8..=11 become 0101). Other bits unchanged,
/// value truncated to the field. mask == 0 → do nothing.
pub fn set_bits(reg: &Reg, mask: u32, value: u32) {
    todo!()
}

/// TODO 2: read the bit field selected by `mask`, shifted down to bit 0.
/// mask == 0 → 0.
pub fn get_bits(reg: &Reg, mask: u32) -> u32 {
    todo!()
}

// ESP32-C3 GPIO register offsets in bytes from the block base (0x6000_4000).
pub const GPIO_OUT: usize = 0x04;
pub const GPIO_OUT_W1TS: usize = 0x08;
pub const GPIO_OUT_W1TC: usize = 0x0C;
pub const GPIO_ENABLE_W1TS: usize = 0x24;
pub const GPIO_PIN_COUNT: u8 = 22;

/// A safe output-pin driver over the GPIO register block.
pub struct GpioOut {
    out: Reg,
    w1ts: Reg,
    w1tc: Reg,
    enable_w1ts: Reg,
}

impl GpioOut {
    /// TODO 3: build the four `Reg`s from `base` + byte offset
    /// (`base.byte_add(GPIO_OUT)` …).
    ///
    /// # Safety
    /// `base` must point to a GPIO register block of at least 0x40 bytes that
    /// stays valid for the lifetime of the returned `GpioOut`.
    pub unsafe fn new(base: *mut u32) -> GpioOut {
        todo!()
    }

    /// TODO 3: write `1 << pin` to GPIO_ENABLE_W1TS. Panic for pin >= 22
    /// with a message containing "GPIO{pin}".
    pub fn enable_output(&self, pin: u8) {
        todo!()
    }

    /// TODO 3: write `1 << pin` to GPIO_OUT_W1TS (never read-modify-write OUT).
    pub fn set_high(&self, pin: u8) {
        todo!()
    }

    /// TODO 3: write `1 << pin` to GPIO_OUT_W1TC.
    pub fn set_low(&self, pin: u8) {
        todo!()
    }

    /// TODO 3: is bit `pin` set in GPIO_OUT?
    pub fn is_set_high(&self, pin: u8) -> bool {
        todo!()
    }

    /// TODO 3: high → low, low → high (using set_high / set_low).
    pub fn toggle(&self, pin: u8) {
        todo!()
    }
}
