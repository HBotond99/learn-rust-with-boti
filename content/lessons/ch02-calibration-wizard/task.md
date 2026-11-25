# Task: load-cell calibration wizard

The wizard asks the operator to put a reference weight on a load cell and type the reading from the display. Your functions are the wizard's logic core. The tests play the operator.

## 1 · `parse_reading(line: &str) -> Result<f32, ParseFloatError>`
Parse one raw input line into an `f32`. Ignore leading/trailing whitespace, including `\r\n`.
- `"  2.50 \n"` → `Ok(2.5)`
- `"2,6"`, `"abc"`, `""` → `Err(…)` (return whatever error `parse` gives you)

## 2 · `compare_reading(measured: f32, target: f32, tolerance: f32) -> Ordering`
- `measured` **strictly below** `target − tolerance` → `Ordering::Less`
- `measured` **strictly above** `target + tolerance` → `Ordering::Greater`
- otherwise (inside the band, edges included) → `Ordering::Equal`

## 3 · `respond(line: &str, target: f32, tolerance: f32) -> &'static str`
The wizard's reply to one input line:
- the line doesn't parse, **or** parses to a non-finite value (`nan`, `inf`) → `"invalid"`
- reading too low → `"too low"`, too high → `"too high"`
- inside the band → `"ok"`

## 4 · `run_wizard(lines: &[&str], target: f32, tolerance: f32) -> Result<usize, &'static str>`
Process the operator's lines in order:
- A line that is `q` (after trimming) → stop with `Err("aborted")`.
- A line whose reply is `"ok"` → stop with `Ok(n)`, where `n` is the number of lines used **including** this one (invalid lines count too).
- Any other line (invalid, too low, too high) → keep going.
- Lines ran out without an `"ok"` → `Err("no input")`.

```hint
For 1, it's one line: trim, then parse. Because the return type says `f32`, `parse()` knows what to produce; no turbofish needed.
```

```hint
For 3, match on the `Result` first, then on the `Ordering`:

    match parse_reading(line) {
        Ok(v) if v.is_finite() => match compare_reading(v, target, tolerance) {
            Ordering::Less => "too low",
            // …
        },
        _ => "invalid",
    }

`Ok(v) if …` is a *match guard*: the arm only matches when the condition is true. A nested `if` inside the `Ok(v)` arm works too.
```

```hint
For 4, count lines as you go. One way:

    let mut used = 0;
    for line in lines {
        used += 1;
        // …
    }

`lines` holds `&str` items, so `line` is a `&&str`. Methods like `.trim()` work on it directly, and you can pass `line` to a function taking `&str`.
```
