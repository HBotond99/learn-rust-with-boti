//! Chapter 3.2 — Data types: integers, overflow, floats, tuples, arrays
//! Press Ctrl+Enter to compile and run the tests.

/// Full-scale value of the 12-bit ADC
pub const ADC_MAX: u16 = 4095;
/// ADC reference voltage in millivolts
pub const VREF_MV: u32 = 3300;

/// TODO 1: raw 12-bit reading -> millivolts (integer, rounds down)
pub fn adc_to_millivolts(raw: u16) -> u32 {
    todo!()
}

/// TODO 2: brighten a grayscale pixel; white must stay white
pub fn brighten(pixel: u8, amount: u8) -> u8 {
    pixel + amount
}

/// TODO 3: elapsed ticks of a free-running u32 timer, also across the wrap-around
pub fn elapsed_ticks(now: u32, before: u32) -> u32 {
    now - before
}

/// TODO 4: mean of 8 samples, without overflowing the sum
pub fn average(samples: [u16; 8]) -> u16 {
    todo!()
}

/// TODO 5: (smallest, largest) sample
pub fn min_max(samples: [u16; 8]) -> (u16, u16) {
    todo!()
}
