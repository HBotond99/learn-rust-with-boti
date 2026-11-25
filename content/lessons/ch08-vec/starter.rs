//! Chapter 8.1 — Vectors & ring buffers
//! Press Ctrl+Enter to compile and run the tests.

/// A fixed-capacity circular buffer for the last `N` ADC samples.
/// No heap: the storage is an array sized at compile time.
pub struct RingBuffer<const N: usize> {
    buf: [u16; N],
    head: usize, // index of the oldest sample
    len: usize,  // number of valid samples, 0..=N
}

impl<const N: usize> RingBuffer<N> {
    /// TODO 1: an empty buffer (all zeros, head 0, len 0)
    pub fn new() -> Self {
        todo!()
    }

    /// TODO 1: number of valid samples
    pub fn len(&self) -> usize {
        todo!()
    }

    /// TODO 1: true when no samples are stored
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// TODO 1: true when len == N
    pub fn is_full(&self) -> bool {
        todo!()
    }

    /// TODO 1: the compile-time capacity N
    pub fn capacity(&self) -> usize {
        todo!()
    }

    /// TODO 2: store a sample; when full, overwrite the oldest and return it
    pub fn push(&mut self, sample: u16) -> Option<u16> {
        todo!()
    }

    /// TODO 3: remove and return the oldest sample
    pub fn pop_oldest(&mut self) -> Option<u16> {
        todo!()
    }

    /// TODO 4: valid samples, oldest -> newest
    pub fn to_vec(&self) -> Vec<u16> {
        todo!()
    }

    /// TODO 5: average of the valid samples, None if empty
    pub fn mean(&self) -> Option<f32> {
        todo!()
    }
}

/// TODO 6: average each group of `factor` samples; drop an incomplete tail;
/// factor 0 -> empty Vec
pub fn decimate(samples: &[u16], factor: usize) -> Vec<u16> {
    todo!()
}
