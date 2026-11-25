pub const ADC_MAX: u16 = 4095;
pub const VREF_MV: u32 = 3300;

pub fn adc_to_millivolts(raw: u16) -> u32 {
    u32::from(raw) * VREF_MV / u32::from(ADC_MAX)
}

pub fn brighten(pixel: u8, amount: u8) -> u8 {
    pixel.saturating_add(amount)
}

pub fn elapsed_ticks(now: u32, before: u32) -> u32 {
    now.wrapping_sub(before)
}

pub fn average(samples: [u16; 8]) -> u16 {
    let mut sum: u32 = 0;
    for s in samples {
        sum += u32::from(s);
    }
    (sum / samples.len() as u32) as u16
}

pub fn min_max(samples: [u16; 8]) -> (u16, u16) {
    let mut lo = samples[0];
    let mut hi = samples[0];
    for s in samples {
        lo = lo.min(s);
        hi = hi.max(s);
    }
    (lo, hi)
}
