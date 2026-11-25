pub trait Pin {
    fn set_high(&mut self);
    fn set_low(&mut self);
    fn is_set_high(&self) -> bool;
}

#[derive(Debug, Default)]
pub struct MockPin {
    pub level: bool,
    pub log: Vec<bool>,
}

impl MockPin {
    pub fn new() -> Self {
        MockPin { level: false, log: Vec::new() }
    }
}

impl Pin for MockPin {
    fn set_high(&mut self) {
        self.level = true;
        self.log.push(true);
    }
    fn set_low(&mut self) {
        self.level = false;
        self.log.push(false);
    }
    fn is_set_high(&self) -> bool {
        self.level
    }
}

pub struct ActiveLow<P: Pin> {
    inner: P,
}

impl<P: Pin> ActiveLow<P> {
    pub fn new(inner: P) -> Self {
        ActiveLow { inner }
    }
    pub fn into_inner(self) -> P {
        self.inner
    }
}

impl<P: Pin> Pin for ActiveLow<P> {
    fn set_high(&mut self) {
        self.inner.set_low();
    }
    fn set_low(&mut self) {
        self.inner.set_high();
    }
    fn is_set_high(&self) -> bool {
        !self.inner.is_set_high()
    }
}

pub fn heartbeat_pattern(t_ms: u32) -> bool {
    let p = t_ms % 1000;
    p < 100 || (200..300).contains(&p)
}

pub struct Blinker<P: Pin> {
    pin: P,
    on_ms: u32,
    off_ms: u32,
    on: bool,
    remaining_ms: u32,
}

impl<P: Pin> Blinker<P> {
    pub fn new(mut pin: P, on_ms: u32, off_ms: u32) -> Self {
        let on_ms = on_ms.max(1);
        let off_ms = off_ms.max(1);
        pin.set_high();
        Blinker { pin, on_ms, off_ms, on: true, remaining_ms: on_ms }
    }

    pub fn tick(&mut self, elapsed_ms: u32) {
        let mut left = elapsed_ms;
        while left >= self.remaining_ms {
            left -= self.remaining_ms;
            self.on = !self.on;
            if self.on {
                self.pin.set_high();
                self.remaining_ms = self.on_ms;
            } else {
                self.pin.set_low();
                self.remaining_ms = self.off_ms;
            }
        }
        self.remaining_ms -= left;
    }

    pub fn is_on(&self) -> bool {
        self.on
    }

    pub fn pin(&self) -> &P {
        &self.pin
    }
}
