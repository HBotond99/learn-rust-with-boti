//! Chapter 4.3 — Slices: windows into sample buffers
//! Press Ctrl+Enter to compile and run the tests.

/// TODO 1: box-car moving average; empty Vec if window is 0 or > len
pub fn moving_average(samples: &[f32], window: usize) -> Vec<f32> {
    todo!()
}

/// TODO 2: first sample above threshold, climb to the peak,
/// return ecg[peak - half_width ..= peak + half_width] clipped to the buffer
/// (empty slice when there is no beat)
pub fn beat_window(ecg: &[i16], threshold: i16, half_width: usize) -> &[i16] {
    todo!()
}

/// TODO 3: (first header_len bytes, the rest); short frame -> (frame, empty)
pub fn split_header(frame: &[u8], header_len: usize) -> (&[u8], &[u8]) {
    todo!()
}

/// TODO 4: first whitespace-separated word, e.g. "  SET kp=1.20\r\n" -> "SET"
pub fn command_name(line: &str) -> &str {
    todo!()
}

/// TODO 5: subtract the block's mean from every element, in place
pub fn remove_dc(block: &mut [f32]) {
    todo!()
}
