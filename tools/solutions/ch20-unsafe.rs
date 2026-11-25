//! Chapter 20.1 — unsafe & memory-mapped registers (reference solution)

use core::ptr;

/// One 32-bit memory-mapped register.
#[derive(Debug, Clone, Copy)]
pub struct Reg {
    ptr: *mut u32,
}

impl Reg {
    /// # Safety
    /// `ptr` must be non-null, 4-byte aligned and valid for volatile reads and
    /// writes for as long as this `Reg` (or any copy of it) is used.
    pub unsafe fn new(ptr: *mut u32) -> Reg {
        Reg { ptr }
    }

    pub fn read(&self) -> u32 {
        // SAFETY: `new`'s contract guarantees `ptr` is valid and aligned.
        unsafe { ptr::read_volatile(self.ptr) }
    }

    pub fn write(&self, value: u32) {
        // SAFETY: `new`'s contract guarantees `ptr` is valid and aligned.
        unsafe { ptr::write_volatile(self.ptr, value) }
    }

    pub fn modify(&self, f: impl FnOnce(u32) -> u32) {
        let old = self.read();
        self.write(f(old));
    }
}

pub fn set_bits(reg: &Reg, mask: u32, value: u32) {
    if mask == 0 {
        return;
    }
    let shift = mask.trailing_zeros();
    reg.modify(|r| (r & !mask) | ((value << shift) & mask));
}

pub fn get_bits(reg: &Reg, mask: u32) -> u32 {
    if mask == 0 {
        return 0;
    }
    (reg.read() & mask) >> mask.trailing_zeros()
}

pub const GPIO_OUT: usize = 0x04;
pub const GPIO_OUT_W1TS: usize = 0x08;
pub const GPIO_OUT_W1TC: usize = 0x0C;
pub const GPIO_ENABLE_W1TS: usize = 0x24;
pub const GPIO_PIN_COUNT: u8 = 22;

pub struct GpioOut {
    out: Reg,
    w1ts: Reg,
    w1tc: Reg,
    enable_w1ts: Reg,
}

impl GpioOut {
    /// # Safety
    /// `base` must point to a GPIO register block of at least 0x40 bytes that
    /// stays valid for the lifetime of the returned `GpioOut`.
    pub unsafe fn new(base: *mut u32) -> GpioOut {
        // SAFETY: the caller promises the whole block is valid, so every offset
        // below 0x40 is in bounds; byte offsets are multiples of 4, so aligned.
        unsafe {
            GpioOut {
                out: Reg::new(base.byte_add(GPIO_OUT)),
                w1ts: Reg::new(base.byte_add(GPIO_OUT_W1TS)),
                w1tc: Reg::new(base.byte_add(GPIO_OUT_W1TC)),
                enable_w1ts: Reg::new(base.byte_add(GPIO_ENABLE_W1TS)),
            }
        }
    }

    fn mask(pin: u8) -> u32 {
        assert!(pin < GPIO_PIN_COUNT, "GPIO{pin} does not exist on the ESP32-C3 (GPIO0..=21)");
        1 << pin
    }

    pub fn enable_output(&self, pin: u8) {
        self.enable_w1ts.write(Self::mask(pin));
    }

    pub fn set_high(&self, pin: u8) {
        self.w1ts.write(Self::mask(pin));
    }

    pub fn set_low(&self, pin: u8) {
        self.w1tc.write(Self::mask(pin));
    }

    pub fn is_set_high(&self, pin: u8) -> bool {
        self.out.read() & Self::mask(pin) != 0
    }

    pub fn toggle(&self, pin: u8) {
        if self.is_set_high(pin) {
            self.set_low(pin);
        } else {
            self.set_high(pin);
        }
    }
}
