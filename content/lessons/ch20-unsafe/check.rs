use task::*;

fn viz(name: &str, json: String) {
    if let Ok(dir) = std::env::var("VIZ_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")), json);
    }
}

/// Simulated peripheral memory: 16 words (0x40 bytes), like the ESP32-C3 GPIO
/// block at 0x6000_4000. All access goes through raw pointers, exactly as the
/// CPU and the peripheral would share it.
struct Periph {
    base: *mut u32,
}

impl Periph {
    fn new() -> Periph {
        let b: Box<[u32; 16]> = Box::new([0; 16]);
        Periph { base: Box::into_raw(b) as *mut u32 }
    }
    fn at(&self, byte_offset: usize) -> *mut u32 {
        assert!(byte_offset < 0x40 && byte_offset % 4 == 0);
        unsafe { self.base.byte_add(byte_offset) }
    }
    fn peek(&self, byte_offset: usize) -> u32 {
        unsafe { self.at(byte_offset).read_volatile() }
    }
    fn poke(&self, byte_offset: usize, v: u32) {
        unsafe { self.at(byte_offset).write_volatile(v) }
    }
    /// What the GPIO hardware does every clock: apply W1TS/W1TC to OUT and
    /// ENABLE, then the write-only registers read back as 0 again.
    fn hw_tick(&self) {
        let out = self.peek(0x04);
        let s = self.peek(0x08);
        let c = self.peek(0x0C);
        self.poke(0x04, (out | s) & !c);
        self.poke(0x08, 0);
        self.poke(0x0C, 0);
        let en = self.peek(0x20);
        self.poke(0x20, en | self.peek(0x24));
        self.poke(0x24, 0);
    }
}

impl Drop for Periph {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.base as *mut [u32; 16])) }
    }
}

#[test]
fn reg_reads_and_writes_the_memory_it_points_to() {
    let p = Periph::new();
    // SAFETY: points into the 16-word block, which outlives `r`.
    let r = unsafe { Reg::new(p.at(0x10)) };
    r.write(0xDEAD_BEEF);
    assert_eq!(p.peek(0x10), 0xDEAD_BEEF, "write() must store to the address the Reg points to");
    p.poke(0x10, 0x1234_5678);
    assert_eq!(r.read(), 0x1234_5678, "read() must load from memory every time (volatile), not a cached copy");
    assert_eq!(p.peek(0x14), 0, "write() must not touch the neighbouring register");
}

#[test]
fn modify_is_a_read_modify_write() {
    let p = Periph::new();
    p.poke(0x00, 0b1010_0000);
    let r = unsafe { Reg::new(p.at(0x00)) };
    r.modify(|v| v | 0b0000_0101);
    assert_eq!(p.peek(0x00), 0b1010_0101, "modify(|v| v | 5) must keep the existing bits and add bits 0 and 2");
    r.modify(|v| v & !0b1000_0000);
    assert_eq!(p.peek(0x00), 0b0010_0101, "modify must clear bit 7 and keep the rest");
}

#[test]
fn set_bits_writes_a_field_and_keeps_the_rest() {
    let p = Periph::new();
    p.poke(0x00, 0xFFFF_FFFF);
    let r = unsafe { Reg::new(p.at(0x00)) };
    // a 4-bit clock divider field in bits 8..=11
    set_bits(&r, 0x0000_0F00, 0x5);
    assert_eq!(p.peek(0x00), 0xFFFF_F5FF, "field 0xF00 set to 5 → only bits 8..=11 change");
    assert_eq!(get_bits(&r, 0x0000_0F00), 5, "get_bits must shift the field down to bit 0");
    set_bits(&r, 0x0000_0F00, 0x1F);
    assert_eq!(p.peek(0x00), 0xFFFF_FFFF, "a value wider than the field must be truncated, not spill into bit 12");
    set_bits(&r, 0, 123);
    assert_eq!(p.peek(0x00), 0xFFFF_FFFF, "mask 0 means: change nothing");
    assert_eq!(get_bits(&r, 0), 0, "mask 0 reads as 0");
    set_bits(&r, 0x8000_0000, 0);
    assert_eq!(get_bits(&r, 0x8000_0000), 0, "the top bit is a field too");
}

#[test]
fn set_high_writes_w1ts_not_out() {
    let p = Periph::new();
    let gpio = unsafe { GpioOut::new(p.base) };
    gpio.set_high(8);
    assert_eq!(p.peek(0x08), 1 << 8, "set_high(8) must write 1<<8 to GPIO_OUT_W1TS (offset 0x08)");
    assert_eq!(p.peek(0x04), 0, "set_high must NOT read-modify-write GPIO_OUT — the hardware does that");
    p.hw_tick();
    assert!(gpio.is_set_high(8), "after the hardware applied W1TS, GPIO_OUT bit 8 is set");

    gpio.set_low(8);
    assert_eq!(p.peek(0x0C), 1 << 8, "set_low(8) must write 1<<8 to GPIO_OUT_W1TC (offset 0x0C)");
    p.hw_tick();
    assert!(!gpio.is_set_high(8), "after W1TC the pin reads low");
}

#[test]
fn enable_output_uses_enable_w1ts() {
    let p = Periph::new();
    let gpio = unsafe { GpioOut::new(p.base) };
    gpio.enable_output(21);
    assert_eq!(p.peek(0x24), 1 << 21, "enable_output(21) must write 1<<21 to GPIO_ENABLE_W1TS (offset 0x24)");
    assert_eq!(p.peek(0x20), 0, "enable_output must not touch GPIO_ENABLE (0x20) directly");
    p.hw_tick();
    gpio.enable_output(2);
    p.hw_tick();
    assert_eq!(p.peek(0x20), (1 << 2) | (1 << 21), "GPIO_ENABLE now has bits 2 and 21 set");
}

#[test]
fn toggle_blinks_the_supermini_led() {
    let p = Periph::new();
    let gpio = unsafe { GpioOut::new(p.base) };
    // another pin that is already high must never be disturbed
    p.poke(0x04, 1 << 3);
    let mut trace = Vec::new();
    for _ in 0..12 {
        gpio.toggle(8);
        p.hw_tick();
        trace.push(if gpio.is_set_high(8) { 1 } else { 0 });
    }
    viz(
        "1_blink",
        format!(
            r#"{{"kind":"plot","title":"GPIO8 (SuperMini LED) driven by your toggle()","xLabel":"tick","yLabel":"level","series":[{{"name":"GPIO8","data":[{}],"step":true}}]}}"#,
            trace.iter().map(|v: &i32| v.to_string()).collect::<Vec<_>>().join(",")
        ),
    );
    assert_eq!(trace, vec![1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0], "toggle must alternate high/low");
    assert!(p.peek(0x04) & (1 << 3) != 0, "GPIO3 was high before and must stay high");
}

#[test]
#[should_panic(expected = "GPIO22")]
fn pins_above_21_panic() {
    let p = Periph::new();
    let gpio = unsafe { GpioOut::new(p.base) };
    gpio.set_high(22);
}
