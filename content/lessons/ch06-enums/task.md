# Task: infusion pump states and a safe pressure reading

The starter defines `AlarmKind`, `PumpState` and the limit constants. You write the functions.

## 1 · `alarm_from_code(code: u8) -> Option<AlarmKind>`
Decode the alarm byte sent by the pump's safety microcontroller:

| code | result |
|---|---|
| `1` | `Some(AlarmKind::Occlusion)` |
| `2` | `Some(AlarmKind::AirInLine)` |
| `3` | `Some(AlarmKind::DoorOpen)` |
| `4` | `Some(AlarmKind::LowBattery)` |
| anything else | `None` |

## 2 · `start_infusion(rate_ml_h: f32) -> Option<PumpState>`
`Some(PumpState::Infusing { rate_ml_h })` if `MIN_RATE_ML_H <= rate_ml_h <= MAX_RATE_ML_H` (both limits allowed), otherwise `None`. `NaN` must give `None`.

## 3 · `PumpState::alarm(&self) -> Option<AlarmKind>`
`Some(kind)` when the state is `Alarm(kind)`, `None` for every other state.

## 4 · `PumpState::delivered_ml(&self, dt_s: f32) -> f32`
Volume that reaches the patient in `dt_s` seconds. `Infusing { rate_ml_h }` → `rate_ml_h · dt_s / 3600`. Every other state → `0.0` (priming fluid goes to waste).

## 5 · `accept_reading(last_valid: Option<f32>, raw_kpa: f32) -> Option<f32>`
Hold-last-valid filter. If `raw_kpa` is finite **and** within `PRESSURE_MIN_KPA..=PRESSURE_MAX_KPA`, return `Some(raw_kpa)`. Otherwise return `last_valid` unchanged, which may still be `None`.

## 6 · `pressure_text(last_valid: Option<f32>) -> String`
`Some(p)` → `p` with one decimal plus `" kPa"` (`"42.5 kPa"`). `None` → `"--- kPa"`.

The last test feeds a glitchy pressure trace (warm-up NaNs, a saturated ADC, a dropout) through your filter and plots it.

```hint
A `match` on a `u8` needs a catch-all arm, because a `u8` has 256 possible values:

    match code {
        1 => Some(AlarmKind::Occlusion),
        // …
        _ => None,
    }
```

```hint
For 2, comparisons with `NaN` are always `false`, so `rate >= MIN && rate <= MAX` already rejects it. Building the variant uses field init shorthand: `PumpState::Infusing { rate_ml_h }`.
```

```hint
For 3 and 4, match on `self`. Because `self` is a reference, a binding like `PumpState::Alarm(kind)` gives you `&AlarmKind`. `AlarmKind` is `Copy`, so `Some(*kind)` copies it out. Use `_ => …` for "every other state".
```

```hint
For 6, `format!("{p:.1} kPa")` formats with one decimal. For the `None` arm, `String::from("--- kPa")`.
```
