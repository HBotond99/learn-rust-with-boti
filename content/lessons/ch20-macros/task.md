# Task: a register-definition DSL

The starter gives you the `Field` type (already implemented) and the **matcher** of every macro. Replace each `todo!` transcriber with real generated code. The tests call your macros directly.

## 1 · `bits!`
- `bits!(lo..=hi)` → the `u32` mask with bits `lo` to `hi` set. `bits!(4..=7)` = `0xF0`, `bits!(0..=31)` = `u32::MAX`.
- `bits!(n)` → `1 << n`.

## 2 · `pins!(p, q, …)`
The OR of `1u32 << p` for every pin expression. `pins!()` = `0`. A trailing comma is allowed (the matcher already handles it).

## 3 · `volts!(vref = V, bits = B; c1, c2, …)`
An array `[f32; N]`, one element per ADC count: `c as f32 * vref / (2^B − 1)`. With 12 bits and 3.3 V, 4095 → 3.3 V.

## 4 · `clamp_all!(lo, hi; a, b, …)`
Assign `a = a.clamp(lo, hi);` for every variable. Works for integers and floats.

## 5 · `register! { NAME @ offset { FIELD: lo..=hi, … } }`
Generate `pub mod NAME { … }` containing:
- `pub const NAME: &str`: the register name as a string (`stringify!($name)`)
- `pub const OFFSET: usize`
- one `pub const FIELD: $crate::Field` per field
- `pub const FIELDS: &[(&str, $crate::Field)]`: `(name, field)` pairs in declaration order
- `pub const USED_MASK: u32`: all field masks ORed together (`Field::mask` is a `const fn`, so this works in a `const`)

Keep the `$(#[$meta])*` and `#[allow(…)]` lines from the starter.

```hint
Paths inside an exported macro should start with `$crate::`, so the expansion works in the test crate:

    ($lo:literal ..= $hi:literal) => {
        $crate::Field { lo: $lo, hi: $hi }.mask()
    };
```

```hint
Start the OR with a zero, then repeat: `0u32 $(| (1u32 << $pin))*`. The same trick gives `USED_MASK`: `0 $(| $field.mask())*`.
```

```hint
An array literal with a repetition inside: `[ $( ($count) as f32 * ($vref) / ((1u32 << ($bits)) - 1) as f32 ),* ]`. The extra parentheses keep `$count` a single expression after expansion.
```

```hint
Repetitions work on items and inside array literals too:

    $( pub const $field: $crate::Field = $crate::Field { lo: $lo, hi: $hi }; )*
    pub const FIELDS: &[(&str, $crate::Field)] = &[ $( (stringify!($field), $field), )* ];
```
