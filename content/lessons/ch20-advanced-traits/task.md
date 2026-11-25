# Task: units, sensors and conversion tables

## 1 · Operators on `Volts`, `Amps`, `Ohms`, `Watts`
Fill in the bodies of the `impl` blocks in the starter:
- `Volts + Volts → Volts`, `Volts − Volts → Volts`, `Volts * f32 → Volts`
- `Volts / Ohms → Amps`, `Volts / Amps → Ohms`, `Amps * Ohms → Volts`
- `Volts * Amps → Watts`
- `Display` for `Volts`: three decimals and the unit, e.g. `"3.300 V"`.

Try `Volts(1.0) + Amps(1.0)` in a `main()` to see the compile error.

## 2 · `trait Sensor { type Output; fn read(&mut self) -> Self::Output; }`
- `ShuntMonitor::new(shunt, drops)` starts at `pos = 0`. Each `read()` returns `drops[pos] / shunt` as `Amps` and advances. After the last sample it **starts over** at the first one.
- `PowerMeter::new(samples)`: same, but returns `V * I` as `Watts`.
- `read_n(sensor, n) -> Vec<S::Output>` calls `read()` `n` times.

The sample vectors are never empty.

## 3 · `type Conversion = fn(f32) -> f32`
- `celsius_to_kelvin` (+273.15), `celsius_to_fahrenheit` (×9/5 + 32), `millivolts_to_volts` (÷1000).
- `conversion_table()` returns `("C->K", …)`, `("C->F", …)`, `("mV->V", …)` and `("V->mV", …)`. The last one is a **closure** `|v| v * 1000.0`.
- `convert(name, x)` finds `name` in the table and applies it, or returns `None`.
- `apply_chain(chain, x)` applies the conversions left to right. An empty chain returns `x`.

## 4 · `halt(reason) -> !` and `checked_current(v, r) -> Amps`
- `halt` panics with the message `"HALT: {reason}"`.
- `checked_current` returns `v / r`, or calls `halt("short circuit")` when `r.0 <= 0.0`. Notice that both `if` branches type-check, because `!` coerces to `Amps`.

```hint
Inside an impl, `self.0` is the wrapped `f32`:

    fn div(self, r: Ohms) -> Amps {
        Amps(self.0 / r.0)
    }
```

```hint
Wrap-around indexing: `let v = self.drops[self.pos % self.drops.len()]; self.pos += 1;`. And since you implemented `Div<Ohms> for Volts`, you can write `v / self.shunt`.
```

```hint
`read_n` is one line with an iterator: `(0..n).map(|_| sensor.read()).collect()`.
```

```hint
For `convert`: `conversion_table().into_iter().find(|(n, _)| *n == name).map(|(_, f)| f(x))`. For `apply_chain`: `chain.iter().fold(x, |acc, f| f(acc))`.
```
