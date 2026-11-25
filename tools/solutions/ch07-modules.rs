/// Layer 0 — PAC: raw register blocks.
/// On the ESP32-C3 these live at fixed addresses; here they are plain RAM for the tests.
pub mod pac {
    #[derive(Debug, Default, Clone, Copy, PartialEq)]
    pub struct Gpio {
        /// bit n = 1 → GPIOn is an output
        pub enable: u32,
        /// bit n = output level of GPIOn
        pub out: u32,
    }
}

/// Layer 1 — HAL: safe, typed access to one peripheral.
pub mod hal {
    pub mod gpio {
        use crate::pac::Gpio;

        /// A pin configured as push-pull output. The pin number is private:
        /// the only way to get an `Output` is `Output::new`, which enables the pin.
        pub struct Output {
            pin: u8,
        }

        impl Output {
            pub fn new(regs: &mut Gpio, pin: u8) -> Output {
                regs.enable |= mask(pin);
                Output { pin }
            }

            pub fn pin(&self) -> u8 {
                self.pin
            }

            pub fn set_high(&self, regs: &mut Gpio) {
                regs.out |= mask(self.pin);
            }

            pub fn set_low(&self, regs: &mut Gpio) {
                regs.out &= !mask(self.pin);
            }

            pub fn is_set_high(&self, regs: &Gpio) -> bool {
                regs.out & mask(self.pin) != 0
            }
        }

        /// private helper: only this module needs it
        fn mask(pin: u8) -> u32 {
            1 << pin
        }
    }
}

/// Layer 2 — drivers: devices built on HAL pins.
pub mod drivers {
    pub mod led {
        use crate::hal::gpio::Output;
        use crate::pac::Gpio;

        pub struct Led {
            out: Output,
            active_low: bool,
        }

        impl Led {
            pub fn new(out: Output, active_low: bool) -> Led {
                Led { out, active_low }
            }

            pub fn on(&self, regs: &mut Gpio) {
                if self.active_low {
                    self.out.set_low(regs);
                } else {
                    self.out.set_high(regs);
                }
            }

            pub fn off(&self, regs: &mut Gpio) {
                if self.active_low {
                    self.out.set_high(regs);
                } else {
                    self.out.set_low(regs);
                }
            }

            pub fn is_on(&self, regs: &Gpio) -> bool {
                self.out.is_set_high(regs) != self.active_low
            }
        }
    }
}

/// Layer 3 — application: what the device does, no register access.
pub mod app {
    use super::drivers::led::Led;
    use super::hal::gpio::Output;
    use super::pac::Gpio;

    /// The SuperMini's on-board LED: GPIO8, active-low
    pub const STATUS_LED_PIN: u8 = 8;

    pub struct App {
        led: Led,
    }

    impl App {
        pub fn init(regs: &mut Gpio) -> App {
            let led = Led::new(Output::new(regs, STATUS_LED_PIN), true);
            led.off(regs);
            App { led }
        }

        pub fn tick(&self, regs: &mut Gpio, t_ms: u32, fault: bool) {
            let on = if fault { t_ms % 200 < 100 } else { t_ms % 1000 < 100 };
            if on {
                self.led.on(regs);
            } else {
                self.led.off(regs);
            }
        }

        pub fn led(&self) -> &Led {
            &self.led
        }
    }
}

pub use drivers::led::Led;
