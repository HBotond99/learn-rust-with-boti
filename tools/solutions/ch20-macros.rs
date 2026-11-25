//! Chapter 20.5 — Macros: a register-definition DSL (reference solution)

/// A contiguous bit field `lo..=hi` inside a 32-bit register.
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

#[macro_export]
macro_rules! bits {
    ($lo:literal ..= $hi:literal) => {
        $crate::Field { lo: $lo, hi: $hi }.mask()
    };
    ($bit:literal) => {
        $crate::Field { lo: $bit, hi: $bit }.mask()
    };
}

#[macro_export]
macro_rules! pins {
    ($($pin:expr),* $(,)?) => {
        0u32 $(| (1u32 << $pin))*
    };
}

#[macro_export]
macro_rules! volts {
    (vref = $vref:expr, bits = $bits:expr; $($count:expr),* $(,)?) => {
        [$(($count) as f32 * ($vref) / ((1u32 << ($bits)) - 1) as f32),*]
    };
}

#[macro_export]
macro_rules! clamp_all {
    ($lo:expr, $hi:expr; $($var:ident),+ $(,)?) => {
        $( $var = $var.clamp($lo, $hi); )+
    };
}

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
            pub const NAME: &str = stringify!($name);
            pub const OFFSET: usize = $offset;
            $( pub const $field: $crate::Field = $crate::Field { lo: $lo, hi: $hi }; )*
            pub const FIELDS: &[(&str, $crate::Field)] = &[
                $( (stringify!($field), $field), )*
            ];
            pub const USED_MASK: u32 = 0 $(| $field.mask())*;
        }
    };
}
