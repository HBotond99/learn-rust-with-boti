use std::collections::HashMap;

pub fn histogram(pixels: &[u8]) -> HashMap<u8, u32> {
    let mut hist = HashMap::new();
    for &p in pixels {
        *hist.entry(p).or_insert(0) += 1;
    }
    hist
}

pub fn most_frequent(hist: &HashMap<u8, u32>) -> Option<u8> {
    let mut best: Option<(u8, u32)> = None;
    for (&v, &c) in hist {
        best = match best {
            Some((bv, bc)) if c < bc || (c == bc && v > bv) => Some((bv, bc)),
            _ => Some((v, c)),
        };
    }
    best.map(|(v, _)| v)
}

pub fn dense_histogram(pixels: &[u8]) -> [u32; 256] {
    let mut hist = [0u32; 256];
    for &p in pixels {
        hist[p as usize] += 1;
    }
    hist
}

pub fn equalization_lut(hist: &HashMap<u8, u32>) -> [u8; 256] {
    let mut lut = [0u8; 256];
    let total: u64 = hist.values().map(|&c| c as u64).sum();
    let mut cdf_min: Option<u64> = None;
    for v in 0..=255u8 {
        let c = hist.get(&v).copied().unwrap_or(0) as u64;
        if c > 0 {
            cdf_min = Some(c);
            break;
        }
    }
    let cdf_min = cdf_min.unwrap_or(0);
    if total == cdf_min {
        for v in 0..256 {
            lut[v] = v as u8;
        }
        return lut;
    }
    let denom = total - cdf_min;
    let mut cdf: u64 = 0;
    for v in 0..=255u8 {
        cdf += hist.get(&v).copied().unwrap_or(0) as u64;
        let num = cdf.saturating_sub(cdf_min) * 255 + denom / 2;
        lut[v as usize] = (num / denom) as u8;
    }
    lut
}

pub fn apply_lut(pixels: &[u8], lut: &[u8; 256]) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len());
    for &p in pixels {
        out.push(lut[p as usize]);
    }
    out
}
