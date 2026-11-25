# Task: board configuration at compile time

Cargo profiles and features live in `Cargo.toml`, which this exercise can't change. So you build the part that lives in code: a board description as a trait with **associated constants**, and **`const fn`s** that derive settings from it.

## 1 · `impl Board for Esp32C3SuperMini` and `impl Board for RpiPico`
Replace the placeholder values:

| constant | ESP32-C3 SuperMini | Raspberry Pi Pico |
|---|---|---|
| `NAME` | `"ESP32-C3 SuperMini"` | `"Raspberry Pi Pico"` |
| `LED_PIN` | `8` | `25` |
| `LED_ACTIVE_LOW` | `true` | `false` |
| `ADC_BITS` | `12` | `12` |
| `CPU_HZ` | `160_000_000` | `125_000_000` |

## 2 · `const fn adc_lsb_uv(vref_mv: u32, bits: u8) -> u32`
The size of one ADC step in **microvolts**: `vref_mv * 1000 / 2^bits`, rounded down. Must work for `bits` up to 24 without overflowing (calculate in `u64`). The doc test above the function must pass too.

## 3 · `const fn timer_config(clock_hz: u32, target_hz: u32) -> Option<(u32, u16)>`
A timer counts at `clock_hz / prescaler` and fires every `reload` counts. Find the **smallest** `prescaler` (starting at 1) for which `reload = clock_hz / (prescaler * target_hz)` (integer division) fits in a `u16`, i.e. is `<= 65_535`. Return `Some((prescaler, reload))`.
Return `None` if `target_hz` is `0` or if `reload` would be `0` (target faster than the clock).

## 4 · `fn led_level<B: Board>(on: bool) -> bool`
The GPIO level (`true` = high) that turns the board's LED on or off. An active-low LED lights up when the pin is **low**.

## 5 · `fn describe<B: Board>() -> String`
Exactly this format, with the clock in whole MHz:

`ESP32-C3 SuperMini: LED on GPIO8 (active low), 12-bit ADC, 160 MHz`

(`active high` for an active-high LED.) The tests also call it with a board type **they** define.

## 6 · `fn build_info() -> String`
`"<profile> build for <target>"`, where profile is `"debug"` if `cfg!(debug_assertions)` is on, else `"release"`, and target is `"bare-metal"` if `cfg!(target_os = "none")`, else `"host"`. The tests run as `debug build for host`.

Keep `adc_lsb_uv` and `timer_config` as `const fn`. Try it out in a `fn main()`: `const T: Option<(u32, u16)> = timer_config(160_000_000, 1_000);`

```hint
For 2, cast before you multiply, so nothing overflows:

    (vref_mv as u64 * 1000 / (1u64 << bits)) as u32
```

```hint
For 3, `for` loops are not allowed in a `const fn` (they use the `Iterator` trait), but `loop` and `while` are. Use `u64` for `prescaler * target_hz`:

    let mut p: u64 = 1;
    loop {
        let reload = clock_hz as u64 / (p * target_hz as u64);
        // reload == 0 → None, reload <= 65_535 → Some(...), else p += 1
    }
```

```hint
For 4, there are four cases, and they collapse into one comparison: the level is "on" exactly when the LED is *not* active-low. `on != B::LED_ACTIVE_LOW`.
```

```hint
For 5, read the constants through the type parameter: `B::NAME`, `B::LED_PIN`, … and build the text with `format!`. Choose `"active low"` / `"active high"` with an `if` expression.
```
