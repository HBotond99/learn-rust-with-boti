//! Board configuration at compile time.

/// Everything the firmware needs to know about a board, as compile-time constants.
pub trait Board {
    const NAME: &'static str;
    const LED_PIN: u8;
    const LED_ACTIVE_LOW: bool;
    const ADC_BITS: u8;
    const CPU_HZ: u32;
}

pub struct Esp32C3SuperMini;
pub struct RpiPico;

impl Board for Esp32C3SuperMini {
    const NAME: &'static str = "ESP32-C3 SuperMini";
    const LED_PIN: u8 = 8;
    const LED_ACTIVE_LOW: bool = true;
    const ADC_BITS: u8 = 12;
    const CPU_HZ: u32 = 160_000_000;
}

impl Board for RpiPico {
    const NAME: &'static str = "Raspberry Pi Pico";
    const LED_PIN: u8 = 25;
    const LED_ACTIVE_LOW: bool = false;
    const ADC_BITS: u8 = 12;
    const CPU_HZ: u32 = 125_000_000;
}

/// Size of one ADC step in microvolts, rounded down.
///
/// # Examples
///
/// ```
/// use task::adc_lsb_uv;
/// assert_eq!(adc_lsb_uv(3300, 12), 805); // 3.3 V over 4096 steps
/// ```
pub const fn adc_lsb_uv(vref_mv: u32, bits: u8) -> u32 {
    (vref_mv as u64 * 1000 / (1u64 << bits)) as u32
}

pub const fn timer_config(clock_hz: u32, target_hz: u32) -> Option<(u32, u16)> {
    if target_hz == 0 {
        return None;
    }
    let mut p: u64 = 1;
    loop {
        let reload = clock_hz as u64 / (p * target_hz as u64);
        if reload == 0 {
            return None;
        }
        if reload <= 65_535 {
            return Some((p as u32, reload as u16));
        }
        p += 1;
    }
}

pub fn led_level<B: Board>(on: bool) -> bool {
    on != B::LED_ACTIVE_LOW
}

pub fn describe<B: Board>() -> String {
    let polarity = if B::LED_ACTIVE_LOW { "active low" } else { "active high" };
    format!(
        "{}: LED on GPIO{} ({polarity}), {}-bit ADC, {} MHz",
        B::NAME,
        B::LED_PIN,
        B::ADC_BITS,
        B::CPU_HZ / 1_000_000
    )
}

pub fn build_info() -> String {
    let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
    let target = if cfg!(target_os = "none") { "bare-metal" } else { "host" };
    format!("{profile} build for {target}")
}
