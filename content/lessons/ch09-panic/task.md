# Task: panic for bugs, `None` for patients

Some of these functions **must panic** with an exact message (the tests check it with `#[should_panic(expected = "…")]`). One must **never** panic.

## 1 · `Calibration::new(gain: f32, offset: f32) -> Calibration`
Calibration constants are programmer-supplied, so a bad value is a bug:
- `gain` is `NaN` or infinite → panic with a message containing **`gain must be finite`**
- `gain == 0.0` → panic with a message containing **`gain must be non-zero`**

Otherwise store both fields.

## 2 · `Calibration::apply(&self, raw: u16) -> f32`
`raw × gain + offset`. No checks needed: `new` already guaranteed a valid gain.

## 3 · `median(window: &mut [u16]) -> u16`
The median of a filter window. You may sort the slice in place.
- Odd length → the middle element.
- Even length → the average of the two middle elements, rounded down (compute in `u32`).
- Empty window → it's a contract violation: panic with a message containing **`median of an empty window`**.

## 4 · `sample_rate_hz(clock_hz: u32, divider: u32) -> u32`
`clock_hz / divider`. The divider comes from the board configuration, so `0` is a bug: use `checked_div(…)` + **`.expect("clock divider must be non-zero")`**.

## 5 · `checked_dose(weight_kg: f32, mg_per_kg: f32, max_mg: f32) -> Option<f32>`
Dose = `weight_kg × mg_per_kg`, typed in by a nurse. This **must not panic**, whatever the input. Return `None` when:
- `weight_kg` is not finite, `≤ 0.0` or `> 300.0`
- `mg_per_kg` is not finite or `< 0.0`
- the dose is greater than `max_mg`

Otherwise `Some(dose)`.

```hint
For 1, `assert!(condition, "message, got {gain}")`. The message can contain extra detail after the required text, because `expected = "…"` only checks that the panic message **contains** it.
```

```hint
For 3, check first, then sort:

    assert!(!window.is_empty(), "median of an empty window");
    window.sort_unstable();
    let n = window.len();

For even `n`, the middle two are `window[n / 2 - 1]` and `window[n / 2]`.
```

```hint
For 4, `clock_hz.checked_div(divider)` returns `Option<u32>`: `None` exactly when `divider == 0`.
```

```hint
For 5, use early returns: `if !weight_kg.is_finite() || weight_kg <= 0.0 || weight_kg > 300.0 { return None; }`. Note that `NaN <= 0.0` is `false`, so `is_finite()` must come first. That's why it's in the list.
```
