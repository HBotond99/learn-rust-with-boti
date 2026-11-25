pub trait OutputPin {
    fn set_high(&mut self);
    fn set_low(&mut self);

    fn set_state(&mut self, high: bool) {
        if high { self.set_high() } else { self.set_low() }
    }
}

pub trait DelayMs {
    fn delay_ms(&mut self, ms: u32);
}

#[derive(Debug)]
pub struct LedPin {
    pub is_high: bool,
    pub rising_edges: u32,
}

impl LedPin {
    pub fn new() -> Self {
        LedPin { is_high: false, rising_edges: 0 }
    }
}

impl OutputPin for LedPin {
    fn set_high(&mut self) {
        if !self.is_high {
            self.rising_edges += 1;
        }
        self.is_high = true;
    }
    fn set_low(&mut self) {
        self.is_high = false;
    }
}

pub fn pulse(pin: &mut impl OutputPin, delay: &mut impl DelayMs, width_ms: u32) {
    pin.set_high();
    delay.delay_ms(width_ms);
    pin.set_low();
}

pub struct Blinker<P: OutputPin, D: DelayMs> {
    pin: P,
    delay: D,
}

impl<P: OutputPin, D: DelayMs> Blinker<P, D> {
    pub fn new(pin: P, delay: D) -> Self {
        Blinker { pin, delay }
    }

    pub fn blink(&mut self, times: u32, on_ms: u32, off_ms: u32) {
        for _ in 0..times {
            self.pin.set_high();
            self.delay.delay_ms(on_ms);
            self.pin.set_low();
            self.delay.delay_ms(off_ms);
        }
    }

    pub fn release(self) -> (P, D) {
        (self.pin, self.delay)
    }
}

pub struct StepperDriver<S, R, D>
where
    S: OutputPin,
    R: OutputPin,
    D: DelayMs,
{
    step: S,
    dir: R,
    delay: D,
    position: i32,
}

impl<S, R, D> StepperDriver<S, R, D>
where
    S: OutputPin,
    R: OutputPin,
    D: DelayMs,
{
    pub fn new(step: S, dir: R, delay: D) -> Self {
        StepperDriver { step, dir, delay, position: 0 }
    }

    pub fn move_steps(&mut self, steps: i32, half_period_ms: u32) {
        if steps == 0 {
            return;
        }
        self.dir.set_state(steps > 0);
        for _ in 0..steps.unsigned_abs() {
            pulse(&mut self.step, &mut self.delay, half_period_ms);
            self.delay.delay_ms(half_period_ms);
        }
        self.position += steps;
    }

    pub fn position(&self) -> i32 {
        self.position
    }
}

pub struct ActiveLow<P: OutputPin> {
    inner: P,
}

impl<P: OutputPin> OutputPin for ActiveLow<P> {
    fn set_high(&mut self) {
        self.inner.set_low();
    }
    fn set_low(&mut self) {
        self.inner.set_high();
    }
}

pub fn active_low<P: OutputPin>(pin: P) -> impl OutputPin {
    ActiveLow { inner: pin }
}
