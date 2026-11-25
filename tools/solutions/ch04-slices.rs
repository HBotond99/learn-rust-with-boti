pub fn moving_average(samples: &[f32], window: usize) -> Vec<f32> {
    let mut out = Vec::new();
    if window == 0 || window > samples.len() {
        return out;
    }
    for w in samples.windows(window) {
        out.push(w.iter().sum::<f32>() / window as f32);
    }
    out
}

pub fn beat_window(ecg: &[i16], threshold: i16, half_width: usize) -> &[i16] {
    let mut i = 0;
    while i < ecg.len() && ecg[i] <= threshold {
        i += 1;
    }
    if i == ecg.len() {
        return &ecg[0..0];
    }
    while i + 1 < ecg.len() && ecg[i + 1] > ecg[i] {
        i += 1;
    }
    let start = i.saturating_sub(half_width);
    let end = (i + half_width + 1).min(ecg.len());
    &ecg[start..end]
}

pub fn split_header(frame: &[u8], header_len: usize) -> (&[u8], &[u8]) {
    if header_len > frame.len() {
        return (frame, &[]);
    }
    frame.split_at(header_len)
}

pub fn command_name(line: &str) -> &str {
    let t = line.trim_start();
    match t.find(char::is_whitespace) {
        Some(i) => &t[..i],
        None => t,
    }
}

pub fn remove_dc(block: &mut [f32]) {
    if block.is_empty() {
        return;
    }
    let mean = block.iter().sum::<f32>() / block.len() as f32;
    for x in block.iter_mut() {
        *x -= mean;
    }
}
