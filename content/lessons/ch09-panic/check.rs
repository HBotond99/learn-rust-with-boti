use task::*;

#[test]
fn calibration_applies_gain_and_offset() {
    // 12-bit ADC → °C: 0.05 °C per count, −40 °C offset
    let cal = Calibration::new(0.05, -40.0);
    assert!((cal.apply(0) - -40.0).abs() < 1e-4, "raw 0 → offset only (−40 °C), got {}", cal.apply(0));
    assert!((cal.apply(1200) - 20.0).abs() < 1e-3, "raw 1200 × 0.05 − 40 = 20 °C, got {}", cal.apply(1200));
    let inverted = Calibration::new(-2.0, 100.0);
    assert!((inverted.apply(10) - 80.0).abs() < 1e-4, "a negative gain is valid (e.g. an NTC), got {}", inverted.apply(10));
}

#[test]
#[should_panic(expected = "gain must be finite")]
fn nan_gain_is_a_bug_and_panics() {
    let _ = Calibration::new(f32::NAN, 0.0);
}

#[test]
#[should_panic(expected = "gain must be non-zero")]
fn zero_gain_is_a_bug_and_panics() {
    let _ = Calibration::new(0.0, 25.0);
}

#[test]
fn median_of_odd_and_even_windows() {
    assert_eq!(median(&mut [2050, 2047, 4095]), 2050, "odd window: the middle value after sorting — the 4095 spike is ignored");
    assert_eq!(median(&mut [7]), 7, "single sample");
    assert_eq!(median(&mut [10, 40, 20, 30]), 25, "even window: average of 20 and 30");
    assert_eq!(median(&mut [1, 2]), 1, "even window average rounds down");
    assert_eq!(median(&mut [4095, 4095]), 4095, "compute the average in u32 to avoid overflow");
}

#[test]
#[should_panic(expected = "median of an empty window")]
fn median_of_empty_window_panics() {
    let _ = median(&mut []);
}

#[test]
fn sample_rate_divides_the_clock() {
    assert_eq!(sample_rate_hz(160_000_000, 160_000), 1_000, "160 MHz / 160 000 = 1 kHz");
    assert_eq!(sample_rate_hz(80_000_000, 3), 26_666_666, "integer division rounds down");
}

#[test]
#[should_panic(expected = "clock divider must be non-zero")]
fn zero_clock_divider_panics_with_expect_message() {
    let _ = sample_rate_hz(160_000_000, 0);
}

#[test]
fn checked_dose_returns_none_instead_of_panicking() {
    let d = checked_dose(70.0, 0.5, 100.0);
    assert!(matches!(d, Some(x) if (x - 35.0).abs() < 1e-4), "70 kg × 0.5 mg/kg = 35 mg, got {d:?}");
    assert_eq!(checked_dose(70.0, 0.0, 100.0), Some(0.0), "0 mg/kg is a valid (zero) dose");
    assert_eq!(checked_dose(300.0, 0.1, 100.0).map(|x| x.round()), Some(30.0), "300 kg is still allowed");

    assert_eq!(checked_dose(0.0, 0.5, 100.0), None, "weight 0 kg");
    assert_eq!(checked_dose(-70.0, 0.5, 100.0), None, "negative weight");
    assert_eq!(checked_dose(700.0, 0.5, 1000.0), None, "700 kg: a typo (70.0 → 700) must be rejected");
    assert_eq!(checked_dose(f32::NAN, 0.5, 100.0), None, "NaN weight — note NaN <= 0.0 is false");
    assert_eq!(checked_dose(f32::INFINITY, 0.5, 100.0), None, "infinite weight");
    assert_eq!(checked_dose(70.0, -0.5, 100.0), None, "negative mg/kg");
    assert_eq!(checked_dose(70.0, f32::NAN, 100.0), None, "NaN mg/kg");
    assert_eq!(checked_dose(70.0, 5.0, 100.0), None, "350 mg exceeds the 100 mg limit");

    // a keypad fuzz test: none of these may panic
    for w in [-1e30, -1.0, 0.0, 1e-30, 2.5, 80.0, 1e30, f32::NAN, f32::NEG_INFINITY] {
        for r in [-1.0, 0.0, 0.25, 1e30, f32::NAN, f32::INFINITY] {
            let _ = checked_dose(w, r, 500.0);
        }
    }
}
