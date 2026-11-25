pub fn min_max(samples: &Vec<i16>) -> (i16, i16) {
    if samples.is_empty() {
        return (0, 0);
    }
    let mut lo = samples[0];
    let mut hi = samples[0];
    for &s in samples {
        if s < lo {
            lo = s;
        }
        if s > hi {
            hi = s;
        }
    }
    (lo, hi)
}

pub fn mean(samples: &Vec<i16>) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut sum: i64 = 0;
    for &s in samples {
        sum += s as i64;
    }
    sum as f32 / samples.len() as f32
}

pub fn calibrate(samples: &mut Vec<i16>, offset: i16, gain: f32) {
    for s in samples.iter_mut() {
        *s = ((*s as f32 - offset as f32) * gain).round() as i16;
    }
}

pub fn remove_baseline(samples: &mut Vec<i16>) {
    let m = mean(samples).round() as i16;
    for s in samples.iter_mut() {
        *s -= m;
    }
}

pub fn swap_buffers(ready: &mut Vec<i16>, filling: &mut Vec<i16>) {
    std::mem::swap(ready, filling);
    filling.clear();
}
