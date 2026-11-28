// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    // ✓ when the answer matches the task, otherwise what it should have been
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 16 words of pretend GPIO peripheral memory. After taking the raw pointer we only touch it
    // through `base`, like real hardware registers.
    let mut mem = [0u32; 16];
    let base = mem.as_mut_ptr();
    // SAFETY (for both closures): base points to 16 live, aligned words and every offset used is below 0x40.
    let peek = |offset: usize| unsafe { base.byte_add(offset).read_volatile() };
    // The "silicon": apply W1TS / W1TC to GPIO_OUT, then clear them (they always read back as 0).
    let hardware_clock = || unsafe {
        let (out, set, clr) = (base.byte_add(GPIO_OUT), base.byte_add(GPIO_OUT_W1TS), base.byte_add(GPIO_OUT_W1TC));
        out.write_volatile((out.read_volatile() | set.read_volatile()) & !clr.read_volatile());
        set.write_volatile(0);
        clr.write_volatile(0);
    };

    // 1: one register: word 15 used as a scratch config register
    // SAFETY: word 15 is inside `mem`, aligned, and outlives `cfg`.
    let cfg = unsafe { Reg::new(base.add(15)) };
    cfg.write(0xFFFF_FFFF);
    println!("1. write(0xFFFFFFFF), read() → 0x{:08X}  {}", cfg.read(), mark(cfg.read() == 0xFFFF_FFFF, "0xFFFFFFFF"));
    cfg.modify(|old| old & !0xFF);
    println!("   modify(clear the low byte) → 0x{:08X}  {}", cfg.read(), mark(cfg.read() == 0xFFFF_FF00, "0xFFFFFF00"));

    // 2: bit fields inside the register
    set_bits(&cfg, 0x0000_0F00, 5);
    println!("2. set_bits(mask 0xF00, 5)   → 0x{:08X}  {}", cfg.read(), mark(cfg.read() == 0xFFFF_F500, "0xFFFFF500 (only bits 8..=11 change)"));
    println!("   get_bits(mask 0xF00)      → {}  {}", get_bits(&cfg, 0xF00), mark(get_bits(&cfg, 0xF00) == 5, "5"));
    cfg.write(0);
    set_bits(&cfg, 0x0000_00F0, 0x13);
    println!("   set_bits(mask 0xF0, 0x13) → 0x{:08X}  {}", cfg.read(), mark(cfg.read() == 0x30, "0x00000030 (0x13 is truncated to 4 bits: 3)"));
    set_bits(&cfg, 0, 7);
    println!("   set_bits(mask 0, 7) → 0x{:08X}, get_bits(mask 0) → {}  {}", cfg.read(), get_bits(&cfg, 0),
        mark(cfg.read() == 0x30 && get_bits(&cfg, 0) == 0, "unchanged 0x00000030 and 0"));

    // 3: drive the LED on GPIO8 through the safe GpioOut layer
    // SAFETY: base points to a 0x40-byte block that lives as long as `gpio`.
    let gpio = unsafe { GpioOut::new(base) };
    gpio.enable_output(8);
    println!("3. enable_output(8): GPIO_ENABLE_W1TS = 0x{:08X}  {}", peek(GPIO_ENABLE_W1TS), mark(peek(GPIO_ENABLE_W1TS) == 1 << 8, "0x00000100"));
    gpio.set_high(8);
    println!("   set_high(8): GPIO_OUT_W1TS = 0x{:08X}  {}", peek(GPIO_OUT_W1TS), mark(peek(GPIO_OUT_W1TS) == 1 << 8, "0x00000100 (write W1TS, not OUT)"));
    hardware_clock();
    println!("   after the hardware applies it: GPIO8 high? {}  {}", gpio.is_set_high(8), mark(gpio.is_set_high(8), "true"));
    gpio.set_high(2); // another pin: GPIO8 must not be disturbed
    hardware_clock();
    println!("   set_high(2): GPIO_OUT = 0x{:08X}  {}", peek(GPIO_OUT), mark(peek(GPIO_OUT) == 0x104, "0x00000104 (GPIO2 and GPIO8)"));
    for want in [false, true, false] {
        gpio.toggle(8);
        hardware_clock();
        println!("   toggle(8) → GPIO8 high? {:<5}  {}", gpio.is_set_high(8), mark(gpio.is_set_high(8) == want, &want.to_string()));
    }
    gpio.set_low(2);
    hardware_clock();
    println!("   set_low(2): GPIO_OUT = 0x{:08X}  {}", peek(GPIO_OUT), mark(peek(GPIO_OUT) == 0, "0x00000000"));
    // gpio.set_high(22) would panic with "GPIO22 does not exist": the ESP32-C3 stops at GPIO21.
}
