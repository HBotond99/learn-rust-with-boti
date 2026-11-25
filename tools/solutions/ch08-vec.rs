pub struct RingBuffer<const N: usize> {
    buf: [u16; N],
    head: usize,
    len: usize,
}

impl<const N: usize> RingBuffer<N> {
    pub fn new() -> Self {
        RingBuffer { buf: [0u16; N], head: 0, len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn is_full(&self) -> bool {
        self.len == N
    }

    pub fn capacity(&self) -> usize {
        N
    }

    pub fn push(&mut self, sample: u16) -> Option<u16> {
        if N == 0 {
            return Some(sample);
        }
        if self.len < N {
            self.buf[(self.head + self.len) % N] = sample;
            self.len += 1;
            None
        } else {
            let old = self.buf[self.head];
            self.buf[self.head] = sample;
            self.head = (self.head + 1) % N;
            Some(old)
        }
    }

    pub fn pop_oldest(&mut self) -> Option<u16> {
        if self.len == 0 {
            return None;
        }
        let old = self.buf[self.head];
        self.head = (self.head + 1) % N;
        self.len -= 1;
        Some(old)
    }

    pub fn to_vec(&self) -> Vec<u16> {
        let mut out = Vec::with_capacity(self.len);
        for i in 0..self.len {
            out.push(self.buf[(self.head + i) % N]);
        }
        out
    }

    pub fn mean(&self) -> Option<f32> {
        if self.len == 0 {
            return None;
        }
        let mut sum: u32 = 0;
        for i in 0..self.len {
            sum += self.buf[(self.head + i) % N] as u32;
        }
        Some(sum as f32 / self.len as f32)
    }
}

pub fn decimate(samples: &[u16], factor: usize) -> Vec<u16> {
    if factor == 0 {
        return Vec::new();
    }
    let groups = samples.len() / factor;
    let mut out = Vec::with_capacity(groups);
    for g in 0..groups {
        let mut sum: u32 = 0;
        for s in &samples[g * factor..(g + 1) * factor] {
            sum += *s as u32;
        }
        out.push((sum / factor as u32) as u16);
    }
    out
}
