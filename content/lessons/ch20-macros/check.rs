use task::*;

fn viz(name: &str, json: String) {
    if let Ok(dir) = std::env::var("VIZ_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")), json);
    }
}

register! {
    /// LEDC-style PWM timer configuration (layout simplified from the ESP32-C3 TRM)
    TIMER_CONF @ 0x00A0 {
        DUTY_RES: 0..=3,
        CLK_DIV: 4..=21,
        PAUSE: 22..=22,
        RST: 23..=23,
    }
}

register! {
    STATUS @ 0x10 { READY: 0..=0, ERR_CODE: 4..=7 }
}

#[test]
fn bits_builds_masks_from_ranges_and_single_bits() {
    let m: u32 = bits!(4..=7);
    assert_eq!(m, 0x0000_00F0, "bits!(4..=7) = 0xF0");
    assert_eq!(bits!(0..=0), 1, "a one-bit range");
    assert_eq!(bits!(3), 0b1000, "bits!(3) (single bit arm) = 1 << 3");
    assert_eq!(bits!(31), 0x8000_0000, "bits!(31) = the top bit");
    assert_eq!(bits!(0..=31), u32::MAX, "the full 32-bit range must not overflow");
}

#[test]
fn pins_ors_any_number_of_pins() {
    assert_eq!(pins!(2, 3, 8), (1 << 2) | (1 << 3) | (1 << 8), "pins!(2, 3, 8)");
    assert_eq!(pins!(8), 1 << 8, "a single pin");
    assert_eq!(pins!(0, 21,), (1 << 0) | (1 << 21), "a trailing comma is allowed");
    assert_eq!(pins!(), 0, "no pins → empty mask");
    let led = 8u8;
    assert_eq!(pins!(led, led + 1), 0b11_0000_0000, "pins can be expressions, not only literals");
}

#[test]
fn volts_converts_a_list_of_adc_counts() {
    let v: &[f32] = &volts!(vref = 3.3, bits = 12; 0, 2048, 4095);
    assert_eq!(v.len(), 3, "one output per input count");
    assert!(v[0].abs() < 1e-6, "0 counts = 0 V, got {}", v[0]);
    assert!((v[1] - 1.6504).abs() < 1e-3, "2048/4095 × 3.3 V ≈ 1.650 V, got {}", v[1]);
    assert!((v[2] - 3.3).abs() < 1e-5, "full scale (4095) = vref, got {}", v[2]);
    let v8: &[f32] = &volts!(vref = 5.0, bits = 8; 255, 51,);
    assert!((v8[0] - 5.0).abs() < 1e-5 && (v8[1] - 1.0).abs() < 1e-5, "8-bit, 5 V: got {v8:?}");
}

#[test]
fn clamp_all_saturates_several_variables_in_place() {
    let mut duty_a = 120;
    let mut duty_b = -15;
    let mut duty_c = 42;
    clamp_all!(0, 100; duty_a, duty_b, duty_c);
    assert_eq!((duty_a, duty_b, duty_c), (100, 0, 42), "each PWM duty clamped to 0..=100");

    let mut pan = 95.0f32;
    clamp_all!(-90.0, 90.0; pan);
    assert_eq!(pan, 90.0, "works for floats and a single variable");
}

#[test]
fn register_generates_name_and_offset() {
    assert_eq!(TIMER_CONF::NAME, "TIMER_CONF", "NAME = stringify!($name)");
    assert_eq!(TIMER_CONF::OFFSET, 0xA0, "OFFSET = the literal after @");
    assert_eq!(STATUS::NAME, "STATUS");
    assert_eq!(STATUS::OFFSET, 0x10);
}

#[test]
fn register_generates_a_field_table() {
    let f = TIMER_CONF::FIELDS;
    assert_eq!(f.len(), 4, "TIMER_CONF has 4 fields, FIELDS has {}", f.len());
    assert_eq!(f[0], ("DUTY_RES", Field { lo: 0, hi: 3 }), "fields in declaration order");
    assert_eq!(f[1], ("CLK_DIV", Field { lo: 4, hi: 21 }));
    assert_eq!(f[3], ("RST", Field { lo: 23, hi: 23 }));
    assert_eq!(STATUS::FIELDS.len(), 2, "STATUS has 2 fields (no trailing comma there)");

    // bit map: one row per field, column 0 = bit 31
    let mut pixels = Vec::new();
    for (_, field) in f {
        for bit in (0..32).rev() {
            pixels.push(if field.mask() & (1 << bit) != 0 { 230 } else { 30 });
        }
    }
    viz(
        "1_layout",
        format!(
            r#"{{"kind":"images","title":"TIMER_CONF bit layout from your register! macro (rows: DUTY_RES, CLK_DIV, PAUSE, RST; left = bit 31)","images":[{{"label":"fields","width":32,"height":{},"pixels":[{}]}}]}}"#,
            f.len(),
            pixels.iter().map(|p: &i32| p.to_string()).collect::<Vec<_>>().join(",")
        ),
    );
}

#[test]
fn register_fields_decode_a_raw_value() {
    // 10-bit duty resolution, divider 80, not paused, reset bit set
    let mut raw = 0u32;
    for (name, field) in TIMER_CONF::FIELDS {
        let v = match *name {
            "DUTY_RES" => 10,
            "CLK_DIV" => 80,
            "RST" => 1,
            _ => 0,
        };
        raw = field.set(raw, v);
    }
    assert_eq!(raw, 10 | (80 << 4) | (1 << 23), "encoding via the generated FIELDS table");
    assert_eq!(TIMER_CONF::USED_MASK, 0x00FF_FFFF, "USED_MASK = all field masks ORed (bits 0..=23)");
    assert_eq!(STATUS::USED_MASK, 0xF1, "STATUS uses bit 0 and bits 4..=7");
    assert_eq!(raw & !TIMER_CONF::USED_MASK, 0, "no reserved bits written");
}
