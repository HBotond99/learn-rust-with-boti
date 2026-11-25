//! Chapter 14 — More about Cargo: board configuration at compile time
//! Press Ctrl+Enter to compile and run the tests.

/// Everything the firmware needs to know about a board, as compile-time constants.
pub trait Board {
    /// Human-readable board name.
    const NAME: &'static str;
    /// GPIO number of the on-board LED.
    const LED_PIN: u8;
    /// `true` if the LED lights up when the pin is driven low.
    const LED_ACTIVE_LOW: bool;
    /// ADC resolution in bits.
    const ADC_BITS: u8;
    /// CPU clock in Hz.
    const CPU_HZ: u32;
}

/// The ESP32-C3 SuperMini (RISC-V, 160 MHz).
pub struct Esp32C3SuperMini;

/// The Raspberry Pi Pico (RP2040, 125 MHz).
pub struct RpiPico;

/// TODO 1: fill in the real values (see the table in the task)
impl Board for Esp32C3SuperMini {
    const NAME: &'static str = "TODO";
    const LED_PIN: u8 = 0;
    const LED_ACTIVE_LOW: bool = false;
    const ADC_BITS: u8 = 0;
    const CPU_HZ: u32 = 0;
}

/// TODO 1: fill in the real values (see the table in the task)
impl Board for RpiPico {
    const NAME: &'static str = "TODO";
    const LED_PIN: u8 = 0;
    const LED_ACTIVE_LOW: bool = false;
    const ADC_BITS: u8 = 0;
    const CPU_HZ: u32 = 0;
}

/// TODO 2: size of one ADC step in microvolts, rounded down.
///
/// # Examples
///
/// ```
/// use task::adc_lsb_uv;
/// assert_eq!(adc_lsb_uv(3300, 12), 805); // 3.3 V over 4096 steps
/// ```
pub const fn adc_lsb_uv(vref_mv: u32, bits: u8) -> u32 {
    todo!()
}

/// TODO 3: smallest prescaler (from 1) whose reload = clock / (prescaler * target)
/// fits in a u16. None if target_hz is 0 or the reload would be 0.
pub const fn timer_config(clock_hz: u32, target_hz: u32) -> Option<(u32, u16)> {
    todo!()
}

/// TODO 4: GPIO level (true = high) that switches the LED on/off
pub fn led_level<B: Board>(on: bool) -> bool {
    todo!()
}

/// TODO 5: "ESP32-C3 SuperMini: LED on GPIO8 (active low), 12-bit ADC, 160 MHz"
pub fn describe<B: Board>() -> String {
    todo!()
}

/// TODO 6: "debug build for host" / "release build for bare-metal" …
pub fn build_info() -> String {
    todo!()
}
