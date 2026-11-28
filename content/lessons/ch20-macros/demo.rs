// ▶ Run (F5) starts here. This example main() uses your macros and shows what they expand to.
// A macro you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    // ✓ when the answer matches the task, otherwise what it should have been
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: bit masks, written the way a datasheet writes them
    let nibble = bits!(4..=7);
    println!("1. bits!(4..=7)  = 0x{nibble:08X}  {}", mark(nibble == 0xF0, "0x000000F0"));
    let all = bits!(0..=31);
    println!("   bits!(0..=31) = 0x{all:08X}  {}", mark(all == u32::MAX, "0xFFFFFFFF"));
    let one = bits!(3);
    println!("   bits!(3)      = 0b{one:b}  {}", mark(one == 0b1000, "0b1000"));

    // 2: one mask for several LED pins
    let leds = pins!(2, 3, 8);
    println!("2. pins!(2, 3, 8) = 0b{leds:b}  {}", mark(leds == 0b1_0000_1100, "0b100001100 (bits 2, 3 and 8)"));
    let none = pins!();
    println!("   pins!()        = {none}  {}", mark(none == 0, "0"));

    // 3: raw ADC counts to volts (12-bit ADC: 0..=4095, 3.3 V reference)
    let v = volts!(vref = 3.3, bits = 12; 0, 1241, 2048, 4095);
    let want = [0.0, 1.000, 1.650, 3.300];
    let ok = v.len() == 4 && v.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.001);
    println!("3. volts!(… 0, 1241, 2048, 4095) = {:.3?} V  {}", v, mark(ok, "[0.000, 1.000, 1.650, 3.300]"));

    // 4: clamp several settings at once; the macro writes one assignment per variable
    let (mut duty, mut speed, mut gain) = (130, -5, 42);
    clamp_all!(0, 100; duty, speed, gain);
    println!("4. clamp_all!(0, 100; 130, −5, 42) → duty {duty}, speed {speed}, gain {gain}  {}",
        mark((duty, speed, gain) == (100, 0, 42), "100, 0, 42"));
    let (mut lo_v, mut hi_v) = (-0.4f32, 3.9f32);
    clamp_all!(0.0, 3.3; lo_v, hi_v);
    println!("   clamp_all!(0.0, 3.3; −0.4, 3.9) → {lo_v}, {hi_v}  {}", mark(lo_v == 0.0 && hi_v == 3.3, "0, 3.3 (floats work too)"));

    // 5: a whole register description in one macro call
    register! {
        /// ADC control register
        ADC_CTRL @ 0x10 {
            ENABLE: 0..=0,
            CHANNEL: 1..=3,
            CLK_DIV: 8..=15,
        }
    }
    println!("5. register {:?} at offset 0x{:02X}  {}", ADC_CTRL::NAME, ADC_CTRL::OFFSET,
        mark(ADC_CTRL::NAME == "ADC_CTRL" && ADC_CTRL::OFFSET == 0x10, "\"ADC_CTRL\" at 0x10"));
    println!("   USED_MASK = 0x{:08X}  {}", ADC_CTRL::USED_MASK, mark(ADC_CTRL::USED_MASK == 0xFF0F, "0x0000FF0F (bit 0, bits 1-3, bits 8-15)"));
    println!("   {} fields  {}", ADC_CTRL::FIELDS.len(), mark(ADC_CTRL::FIELDS.len() == 3, "3: ENABLE, CHANNEL, CLK_DIV"));

    // write ENABLE = 1, CHANNEL = 5, CLK_DIV = 80 into one register value, field by field
    let mut raw = 0u32;
    for ((name, field), value) in ADC_CTRL::FIELDS.iter().zip([1, 5, 80]) {
        raw = field.set(raw, value);
        println!("     {name:<8} bits {:>2}..={:<2} mask 0x{:08X} ← {value:<3} register now 0x{raw:08X}", field.lo, field.hi, field.mask());
    }
    println!("   final register value 0x{raw:08X}  {}", mark(raw == 0x500B, "0x0000500B"));
}
