# Task: the infusion pump state machine

The starter defines `AlarmKind`, `PumpState`, `Event` and the constants. You write four functions.

## 1 · `next(state: PumpState, event: Event) -> PumpState`
Write **one** `match (state, event)`. The rules, **in this order** (the first that applies wins):

| # | state | event | next state |
|---|---|---|---|
| 1 | `Alarm(AirInLine)` | `AlarmAck` | `Idle` (the set must be re-primed) |
| 2 | `Alarm(Occlusion { .. })` | `AlarmAck` | `Ready` (line still primed) |
| 3 | `Alarm(_)` | anything else | unchanged: **alarms latch** |
| 4 | any | `Stop` | `Idle` |
| 5 | `Priming` or `Infusing` | `AirDetected` | `Alarm(AirInLine)` |
| 6 | `Infusing` | `Pressure { kpa }` with `kpa > OCCLUSION_KPA` | `Alarm(Occlusion { kpa })` |
| 7 | `Idle` | `Prime` | `Priming { remaining_ml: PRIME_VOLUME_ML }` |
| 8 | `Priming { remaining_ml }` | `Tick { dt_s }` | `left = remaining_ml − PRIME_RATE_ML_S · dt_s`; `Ready` if `left <= 0`, else `Priming { remaining_ml: left }` |
| 9 | `Ready` | `Start { rate_ml_h, vtbi_ml }` with `MIN_RATE_ML_H <= rate_ml_h <= MAX_RATE_ML_H` and `vtbi_ml > 0` | `Infusing { rate_ml_h, remaining_ml: vtbi_ml }` |
| 10 | `Infusing { rate_ml_h, remaining_ml }` | `Tick { dt_s }` | `left = remaining_ml − rate_ml_h · dt_s / 3600`; `Complete` if `left <= 0`, else `Infusing` with `left` |
| 11 | `Infusing { … }` | `Pause` | `Paused` with the same rate and remaining volume |
| 12 | `Paused { … }` | `Resume` | `Infusing` with the same rate and remaining volume |
| 13 | anything else | | unchanged |

## 2 · `motor_enabled(state: &PumpState) -> bool`
`true` for `Priming` and `Infusing`, `false` for every other state. **Name every variant, with no `_`.** Then a future `PumpState::Bolus` won't compile until someone decides whether the motor runs.

## 3 · `remaining_ml(state: &PumpState) -> Option<f32>`
`Some(remaining_ml)` for `Infusing` and `Paused`, `None` otherwise. Use **`if let`** with an or-pattern that binds `remaining_ml` in both alternatives.

## 4 · `alarm_message(state: &PumpState) -> Option<String>`
Start with **`let PumpState::Alarm(kind) = state else { return None; };`**. Then `Occlusion { kpa }` → `"OCCLUSION 95 kPa"` (kPa with no decimals, `{kpa:.0}`), `AirInLine` → `"AIR IN LINE"`.

```hint
Matching on a tuple of two enums. Name the whole value with `s @` when you want to return it unchanged:

    match (state, event) {
        (PumpState::Alarm(AlarmKind::AirInLine), Event::AlarmAck) => PumpState::Idle,
        // …
        (s @ PumpState::Alarm(_), _) => s,
        // …
        (s, _) => s,
    }
```

```hint
Rules 6 and 9 need a **match guard**, an `if` after the pattern:

    (PumpState::Infusing { .. }, Event::Pressure { kpa }) if kpa > OCCLUSION_KPA => …

`(MIN_RATE_ML_H..=MAX_RATE_ML_H).contains(&rate_ml_h)` is a tidy range check, and it's `false` for NaN.
```

```hint
Typing `PumpState::` everywhere gets long. Inside the function you can write `use PumpState::*;` and then just `Idle`, `Ready`, `Infusing { .. }`.
```

```hint
An or-pattern in `if let` must bind the same names in every alternative:

    if let PumpState::Infusing { remaining_ml, .. } | PumpState::Paused { remaining_ml, .. } = state {
        Some(*remaining_ml)
    } else {
        None
    }
```
