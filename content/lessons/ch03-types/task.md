# Task: ADC, pixels & timers

Five small functions, each about choosing the **right type and the right overflow behaviour**.

## 1 · `adc_to_millivolts(raw: u16) -> u32`
12-bit ADC (`ADC_MAX = 4095`) with a 3300 mV reference. `4095 → 3300`, `0 → 0`, `2048 → 1650` (integer maths, rounds down). Watch the intermediate product!

## 2 · `brighten(pixel: u8, amount: u8) -> u8`
Add `amount` to a grayscale pixel. Bright pixels must **stay white**, not wrap around to black. The test draws your result as an image next to what naive wrapping would produce.

## 3 · `elapsed_ticks(now: u32, before: u32) -> u32`
Ticks elapsed on a free-running timer, **including across the overflow** from `u32::MAX` to `0`.

## 4 · `average(samples: [u16; 8]) -> u16`
Mean of 8 ADC samples (integer division). The samples may be full-scale 16-bit values, so the **sum** must not overflow.

## 5 · `min_max(samples: [u16; 8]) -> (u16, u16)`
Return the smallest and largest sample as a tuple.

```hint
For 1 and 4, widen *before* the arithmetic: `u32::from(raw)`. The result of `average` fits in `u16` again, so convert back with `as u16` (safe here, because the mean of u16 values always fits).
```

```hint
For 4 and 5, loops are formally the next lesson, but here's how to visit every element:

    let mut sum: u32 = 0;
    for s in samples {
        sum += u32::from(s);
    }
```

```hint
For 5, start with `let mut lo = samples[0];` and `let mut hi = samples[0];`. Integers also have `.min()` and `.max()`: `lo = lo.min(s);`
```
