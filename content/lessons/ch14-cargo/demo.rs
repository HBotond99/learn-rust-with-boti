// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the slider under the Run output to ask the timer for another frequency: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let ok = |good: bool, expected: &str| if good { "✓".to_string() } else { format!("✗ expected {expected}") };
    type Esp = Esp32C3SuperMini;

    // 1 · the board constants, read straight from the types (no object needed: they belong to the type)
    println!("1. {} — LED GPIO{}, active low: {}, {}-bit ADC, {} Hz  {}", Esp::NAME, Esp::LED_PIN, Esp::LED_ACTIVE_LOW, Esp::ADC_BITS, Esp::CPU_HZ,
        ok((Esp::NAME, Esp::LED_PIN, Esp::LED_ACTIVE_LOW, Esp::ADC_BITS, Esp::CPU_HZ) == ("ESP32-C3 SuperMini", 8, true, 12, 160_000_000), "the values from the table"));
    println!("   {} — LED GPIO{}, active low: {}, {}-bit ADC, {} Hz  {}", RpiPico::NAME, RpiPico::LED_PIN, RpiPico::LED_ACTIVE_LOW, RpiPico::ADC_BITS, RpiPico::CPU_HZ,
        ok((RpiPico::NAME, RpiPico::LED_PIN, RpiPico::LED_ACTIVE_LOW, RpiPico::ADC_BITS, RpiPico::CPU_HZ) == ("Raspberry Pi Pico", 25, false, 12, 125_000_000), "the values from the table"));

    // 2 · one ADC step in microvolts (as a const fn it could also fill a `const`, computed while compiling)
    let lsb_12 = adc_lsb_uv(3300, 12);
    let lsb_16 = adc_lsb_uv(5000, 16);
    println!("2. adc_lsb_uv(3300 mV, 12 bits) → {lsb_12} µV per step  {}", ok(lsb_12 == 805, "805"));
    println!("   adc_lsb_uv(5000 mV, 16 bits) → {lsb_16} µV per step  {}", ok(lsb_16 == 76, "76 (rounded down)"));

    // 3 · timer settings: the fixed examples, then the frequency from the slider
    let tick = timer_config(160_000_000, 1_000);
    let slow = timer_config(125_000_000, 1);
    println!("3. timer_config(160 MHz, 1 kHz) → {tick:?}  {}", ok(tick == Some((3, 53_333)), "Some((3, 53333))"));
    println!("   timer_config(125 MHz, 1 Hz)  → {slow:?}  {}", ok(slow == Some((1908, 65_513)), "Some((1908, 65513))"));
    let (zero, fast) = (timer_config(125_000_000, 0), timer_config(1_000, 2_000));
    println!("   0 Hz → {zero:?}  {}, faster than the clock → {fast:?}  {}", ok(zero.is_none(), "None"), ok(fast.is_none(), "None"));
    let target = boti::slider("timer target (Hz)", 50.0, 1.0, 20_000.0).round() as u32;
    match timer_config(Esp::CPU_HZ, target) {
        Some((p, r)) => {
            let actual = Esp::CPU_HZ as f64 / (p as f64 * r as f64);
            println!("   slider: {target} Hz on the ESP32-C3 → prescaler {p}, reload {r} → really {actual:.3} Hz ({:+.4} % off)", (actual / target as f64 - 1.0) * 100.0);
        }
        None => println!("   slider: {target} Hz on the ESP32-C3 → None"),
    }

    // 4 · which pin level turns the LED on? Blink for 8 periods and draw it
    let on_off: Vec<bool> = (0..16).map(|i| i % 2 == 0).collect();
    let as_num = |levels: Vec<bool>| levels.iter().map(|&b| b as u8).collect::<Vec<u8>>();
    let esp_pin = as_num(on_off.iter().map(|&on| led_level::<Esp>(on)).collect());
    let pico_pin = as_num(on_off.iter().map(|&on| led_level::<RpiPico>(on)).collect());
    let (e, p) = (led_level::<Esp>(true), led_level::<RpiPico>(true));
    println!("4. LED on → ESP32-C3 pin {}  {}, Pico pin {}  {}", if e { "high" } else { "low" }, ok(!e, "low (active low)"), if p { "high" } else { "low" }, ok(p, "high"));
    boti::chart("led_level: the same blink, two boards").x_label("half-period").y_label("1 = on / high")
        .steps("LED on", &as_num(on_off.clone())).steps("ESP32-C3 pin (active low)", &esp_pin).steps("Pico pin (active high)", &pico_pin).show();

    // 5 · human-readable descriptions, generic over the board type
    let (de, dp) = (describe::<Esp>(), describe::<RpiPico>());
    println!("5. {de}  {}", ok(de == "ESP32-C3 SuperMini: LED on GPIO8 (active low), 12-bit ADC, 160 MHz", "\"ESP32-C3 SuperMini: LED on GPIO8 (active low), 12-bit ADC, 160 MHz\""));
    println!("   {dp}  {}", ok(dp == "Raspberry Pi Pico: LED on GPIO25 (active high), 12-bit ADC, 125 MHz", "\"Raspberry Pi Pico: LED on GPIO25 (active high), 12-bit ADC, 125 MHz\""));

    // 6 · how was this program built? (cfg! is decided by the compiler: debug for ▶ Run and the tests)
    println!("6. build_info() → {:?}", build_info());
}
