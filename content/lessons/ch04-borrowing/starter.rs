//! Chapter 4.2 — References & borrowing
//! Press Ctrl+Enter to compile and run the tests.

/// TODO 1: (min, max) of the buffer; (0, 0) when empty
pub fn min_max(samples: &Vec<i16>) -> (i16, i16) {
    todo!()
}

/// TODO 2: arithmetic mean; 0.0 when empty (sum in a wider type!)
pub fn mean(samples: &Vec<i16>) -> f32 {
    todo!()
}

/// TODO 3: in place: new = round((old - offset) * gain), saturated to i16
pub fn calibrate(samples: &mut Vec<i16>, offset: i16, gain: f32) {
    todo!()
}

/// TODO 4: subtract the rounded mean from every sample
pub fn remove_baseline(samples: &mut Vec<i16>) {
    todo!()
}

/// TODO 5: `ready` gets the freshly filled samples,
/// `filling` gets the old `ready` buffer, emptied
pub fn swap_buffers(ready: &mut Vec<i16>, filling: &mut Vec<i16>) {
    todo!()
}
