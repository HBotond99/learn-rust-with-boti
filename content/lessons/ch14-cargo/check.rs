use task::*;

/// A board the tests define themselves: your generic functions must work for it too.
struct BenchRig;
impl Board for BenchRig {
    const NAME: &'static str = "Bench rig";
    const LED_PIN: u8 = 2;
    const LED_ACTIVE_LOW: bool = false;
    const ADC_BITS: u8 = 10;
    const CPU_HZ: u32 = 16_000_000;
}

#[test]
fn esp32c3_supermini_constants() {
    assert_eq!(Esp32C3SuperMini::NAME, "ESP32-C3 SuperMini");
    assert_eq!(Esp32C3SuperMini::LED_PIN, 8, "the SuperMini's blue LED is on GPIO8");
    assert!(Esp32C3SuperMini::LED_ACTIVE_LOW, "the SuperMini's LED is wired active-low");
    assert_eq!(Esp32C3SuperMini::ADC_BITS, 12);
    assert_eq!(Esp32C3SuperMini::CPU_HZ, 160_000_000, "160 MHz, written as Hz");
}

#[test]
fn rpi_pico_constants() {
    assert_eq!(RpiPico::NAME, "Raspberry Pi Pico");
    assert_eq!(RpiPico::LED_PIN, 25, "the Pico's LED is on GPIO25");
    assert!(!RpiPico::LED_ACTIVE_LOW, "the Pico's LED is active-high");
    assert_eq!(RpiPico::ADC_BITS, 12);
    assert_eq!(RpiPico::CPU_HZ, 125_000_000);
}

#[test]
fn adc_step_size_in_microvolts() {
    assert_eq!(adc_lsb_uv(3300, 12), 805, "3.3 V / 4096 = 805.66 µV, rounded down");
    assert_eq!(adc_lsb_uv(3300, 10), 3222, "3.3 V / 1024 = 3222.6 µV");
    assert_eq!(adc_lsb_uv(2500, 16), 38, "2.5 V / 65536 = 38.1 µV");
    assert_eq!(adc_lsb_uv(5000, 24), 0, "24 bits at 5 V: 0.298 µV rounds down to 0 — and must not overflow");
    assert_eq!(
        adc_lsb_uv(3300, Esp32C3SuperMini::ADC_BITS),
        805,
        "works with the board's associated constant"
    );
}

#[test]
fn timer_picks_smallest_prescaler_that_fits_16_bits() {
    assert_eq!(timer_config(160_000_000, 50_000), Some((1, 3200)), "50 kHz PWM: 3200 counts, no prescaler needed");
    assert_eq!(
        timer_config(160_000_000, 1_000),
        Some((3, 53_333)),
        "1 kHz tick: 160000 and 80000 don't fit in u16, prescaler 3 gives 53333"
    );
    assert_eq!(timer_config(125_000_000, 1), Some((1908, 65_513)), "1 Hz from 125 MHz needs prescaler 1908");
    assert_eq!(timer_config(16_000_000, 1_000), Some((1, 16_000)));
}

#[test]
fn timer_rejects_impossible_targets() {
    assert_eq!(timer_config(160_000_000, 0), None, "0 Hz is not a frequency");
    assert_eq!(timer_config(1_000, 2_000), None, "a timer can't fire faster than its clock");
    let (p, r) = timer_config(Esp32C3SuperMini::CPU_HZ, 440).expect("440 Hz is reachable");
    let actual = Esp32C3SuperMini::CPU_HZ as f64 / (p as f64 * r as f64);
    assert!((actual - 440.0).abs() < 0.5, "prescaler {p}, reload {r} gives {actual:.2} Hz, expected ≈ 440 Hz");
}

#[test]
fn led_level_respects_polarity() {
    assert!(!led_level::<Esp32C3SuperMini>(true), "active-low: drive the pin LOW to switch the LED on");
    assert!(led_level::<Esp32C3SuperMini>(false), "active-low: drive the pin HIGH to switch it off");
    assert!(led_level::<RpiPico>(true), "active-high: HIGH = on");
    assert!(!led_level::<RpiPico>(false), "active-high: LOW = off");
}

#[test]
fn describe_formats_any_board() {
    assert_eq!(describe::<Esp32C3SuperMini>(), "ESP32-C3 SuperMini: LED on GPIO8 (active low), 12-bit ADC, 160 MHz");
    assert_eq!(describe::<RpiPico>(), "Raspberry Pi Pico: LED on GPIO25 (active high), 12-bit ADC, 125 MHz");
    assert_eq!(
        describe::<BenchRig>(),
        "Bench rig: LED on GPIO2 (active high), 10-bit ADC, 16 MHz",
        "describe must use the trait constants, not hard-coded boards"
    );
}

#[test]
fn build_info_reports_cfg() {
    let expected = format!("{} build for host", if cfg!(debug_assertions) { "debug" } else { "release" });
    assert_eq!(build_info(), expected, "use cfg!(debug_assertions) and cfg!(target_os = \"none\")");
}
