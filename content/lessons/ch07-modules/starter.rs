//! Chapter 7 — Modules, paths & visibility
//! Press Ctrl+Enter to compile and run the tests.
//!
//! This file does NOT compile yet: the layers can't see each other.
//! Read the compiler errors ("cannot find type", "module is private",
//! "function is private"), fix the visibility
//! and `use` lines, then fill in the todo!() bodies.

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
    // TODO 1: the drivers (and the tests) need `hal::gpio::Output`
    mod gpio {
        use crate::pac::Gpio;

        /// A pin configured as push-pull output. Keep `pin` private:
        /// the only way to get an `Output` must be `Output::new`.
        pub struct Output {
            pin: u8,
        }

        impl Output {
            /// sets bit `pin` in `regs.enable`, leaves `out` alone
            pub fn new(regs: &mut Gpio, pin: u8) -> Output {
                regs.enable |= mask(pin);
                Output { pin }
            }

            pub fn pin(&self) -> u8 {
                self.pin
            }

            /// TODO 2: set only this pin's bit in `regs.out`
            pub fn set_high(&self, regs: &mut Gpio) {
                todo!()
            }

            /// TODO 2: clear only this pin's bit in `regs.out`
            pub fn set_low(&self, regs: &mut Gpio) {
                todo!()
            }

            pub fn is_set_high(&self, regs: &Gpio) -> bool {
                regs.out & mask(self.pin) != 0
            }
        }

        /// private helper: keep it private, only this module needs it
        fn mask(pin: u8) -> u32 {
            1 << pin
        }
    }
}

/// Layer 2 — drivers: devices built on HAL pins.
// TODO 3: the tests use the path `task::drivers::led::Led`
mod drivers {
    pub mod led {
        use crate::hal::gpio::Output;
        use crate::pac::Gpio;

        pub struct Led {
            out: Output,
            active_low: bool,
        }

        impl Led {
            // TODO 4: the application layer can't call this yet
            fn new(out: Output, active_low: bool) -> Led {
                Led { out, active_low }
            }

            /// TODO 5: light the LED (active-low: drive the pin LOW)
            pub fn on(&self, regs: &mut Gpio) {
                todo!()
            }

            /// TODO 5: LED dark
            pub fn off(&self, regs: &mut Gpio) {
                todo!()
            }

            /// TODO 5: is the LED lit right now? (read the pin level, mind active_low)
            pub fn is_on(&self, regs: &Gpio) -> bool {
                todo!()
            }
        }
    }
}

/// Layer 3 — application: what the device does, no register access.
pub mod app {
    // TODO 6: bring `Led`, `Output` and `Gpio` into scope with `use super::…`

    /// The SuperMini's on-board LED: GPIO8, active-low
    pub const STATUS_LED_PIN: u8 = 8;

    pub struct App {
        led: Led,
    }

    impl App {
        /// enable GPIO8 as output, wrap it in an active-low Led, switch it off
        pub fn init(regs: &mut Gpio) -> App {
            let led = Led::new(Output::new(regs, STATUS_LED_PIN), true);
            led.off(regs);
            App { led }
        }

        /// TODO 7: heartbeat: LED on while t_ms % 1000 < 100;
        /// with `fault`: fast blink, on while t_ms % 200 < 100
        pub fn tick(&self, regs: &mut Gpio, t_ms: u32, fault: bool) {
            todo!()
        }

        pub fn led(&self) -> &Led {
            &self.led
        }
    }
}

// TODO 8: re-export the LED driver at the crate root, so users can write `task::Led`
