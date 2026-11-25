//! Chapter 20.5 — Macros: a register-definition DSL
//! Press Ctrl+Enter to compile and run the tests.
//!
//! The *matchers* (left side of each `=>`) are given. Your job is the
//! *transcribers* (right side): replace each `todo!` with the generated code.

/// A contiguous bit field `lo..=hi` inside a 32-bit register. (Done for you.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub lo: u32,
    pub hi: u32,
}

impl Field {
    pub const fn width(self) -> u32 {
        self.hi - self.lo + 1
    }

    pub const fn mask(self) -> u32 {
        if self.width() >= 32 {
            u32::MAX
        } else {
            ((1u32 << self.width()) - 1) << self.lo
        }
    }

    pub const fn get(self, raw: u32) -> u32 {
        (raw & self.mask()) >> self.lo
    }

    pub const fn set(self, raw: u32, value: u32) -> u32 {
        (raw & !self.mask()) | ((value << self.lo) & self.mask())
    }
}

/// TODO 1: `bits!(4..=7)` → 0xF0, `bits!(3)` → 0b1000.
/// Hint: build a `$crate::Field` and call `.mask()`.
#[macro_export]
macro_rules! bits {
    ($lo:literal ..= $hi:literal) => {{
        let mask: u32 = todo!("bits!(lo..=hi)");
        mask
    }};
    ($bit:literal) => {{
        let mask: u32 = todo!("bits!(bit)");
        mask
    }};
}

/// TODO 2: `pins!(2, 3, 8)` → (1<<2) | (1<<3) | (1<<8); `pins!()` → 0.
#[macro_export]
macro_rules! pins {
    ($($pin:expr),* $(,)?) => {{
        let mask: u32 = todo!("pins!");
        mask
    }};
}

/// TODO 3: `volts!(vref = 3.3, bits = 12; 0, 2048, 4095)` → an array
/// `[f32; 3]` with count × vref / (2^bits − 1) for each count.
#[macro_export]
macro_rules! volts {
    (vref = $vref:expr, bits = $bits:expr; $($count:expr),* $(,)?) => {{
        let v: Vec<f32> = todo!("volts!");
        v
    }};
}

/// TODO 4: `clamp_all!(0, 100; a, b, c)` → a = a.clamp(0, 100); b = …; c = …;
#[macro_export]
macro_rules! clamp_all {
    ($lo:expr, $hi:expr; $($var:ident),+ $(,)?) => {
        todo!("clamp_all!")
    };
}

/// TODO 5: generate a module named `$name` with
///   NAME: &str (use `stringify!`), OFFSET: usize,
///   one `pub const FIELD: $crate::Field` per field,
///   FIELDS: &[(&str, $crate::Field)] in declaration order,
///   USED_MASK: u32 = every field's mask ORed together.
#[macro_export]
macro_rules! register {
    (
        $(#[$meta:meta])*
        $name:ident @ $offset:literal {
            $( $field:ident : $lo:literal ..= $hi:literal ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[allow(non_snake_case, dead_code)]
        pub mod $name {
            pub const NAME: &str = "";
            pub const OFFSET: usize = 0;
            pub const FIELDS: &[(&str, $crate::Field)] = &[];
            pub const USED_MASK: u32 = 0;
        }
    };
}
