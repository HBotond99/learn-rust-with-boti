# Task: a plug-in sensor bus and a recorder state machine

## 1 · `impl Sensor for Thermistor` and `for Photodiode`
- `Thermistor`: `name()` returns its name. `read()` returns the current `celsius` and **then** adds `drift_per_read` to it (a slowly warming probe). `unit()` is `"°C"` (override the default).
- `Photodiode`: `name()` returns its name, `read()` returns `volts`, and the unit stays the trait's default `"V"`.

## 2 · `sensor_from_config(kind: &str, name: &str) -> Option<Box<dyn Sensor>>`
Build a sensor chosen at **runtime**, for example from a config file:
- `"thermistor"` → a `Thermistor` with that name, `25.0` °C, no drift
- `"photodiode"` → a `Photodiode` with that name, `1.2` V
- anything else (case-sensitive) → `None`

## 3 · `poll_all(bus: &mut [Box<dyn Sensor>]) -> Vec<String>`
Read every sensor **once**, in order, and format each as `"name: value unit"` with **one decimal**, e.g. `"t_core: 37.0 °C"`. The tests put a sensor type you have never seen on the bus.

## 4 · `average_reading<S: Sensor + ?Sized>(sensor: &mut S, n: u32) -> f32`
Read the sensor `n` times and return the average; `n = 0` → `0.0`. The tests call it with a concrete `&mut Thermistor` (static dispatch) **and** with `bus[0].as_mut()`, a `&mut dyn Sensor`.

## 5 · `impl State for Idle / Recording / Review`
A patient-monitor recording workflow. `name()` returns `"Idle"`, `"Recording"` or `"Review"`.

| state | event | next state |
|---|---|---|
| Idle | `Start` | Recording |
| Recording | `Stop` | Review |
| Recording | `Discard` | Idle |
| Review | `Export` or `Discard` | Idle |
| any | anything else | stays the same |

`Recording` overrides `is_recording()` to return `true`.

## 6 · `Recorder`
- `new()` starts in `Idle`
- `handle(&mut self, event)` replaces the state with `state.next(event)`
- `state_name()` and `is_recording()` ask the current state

```hint
For 3, read first, then format: `read()` needs `&mut`, and `name()`/`unit()` borrow the sensor again.

    let v = s.read();
    format!("{}: {:.1} {}", s.name(), v, s.unit())
```

```hint
For 2, a `match kind { "thermistor" => Some(Box::new(Thermistor { … })), … }`. The `Box<Thermistor>` is converted to `Box<dyn Sensor>` automatically because the return type says so.
```

```hint
For 5, "stay the same" means returning the box you were given: `_ => self`.
```

```hint
For 6, `handle` can't move the `Box` out of `&mut self` directly. That's what the `Option` is for:

    if let Some(s) = self.state.take() {
        self.state = Some(s.next(event));
    }

`state_name` can use `self.state.as_ref().map(|s| s.name())`.
```
