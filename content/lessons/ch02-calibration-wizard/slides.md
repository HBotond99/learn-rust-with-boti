# The guessing game, re-imagined

The book's chapter 2 builds a guessing game: read a number, compare it with a secret, say "too small" or "too big", repeat. We build the same program with an engineering job: a **serial-console calibration wizard**.

```
== Load-cell calibration ==
Put the 2.500 kg reference weight on the cell.
Enter the reading shown on the display: 2.31
  too low, adjusting gain...
Enter the reading shown on the display: 2,6
  invalid input, try again
Enter the reading shown on the display: 2.52
  ok: within ±0.05 kg after 3 lines
```

Same skeleton as the game: **read a line → parse it → compare → loop until done**. The book uses the `rand` crate for the secret; we don't need it, because the "secret" is the reference value.

```book
[2. Programming a Guessing Game](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html)
```

---

# Reading a line

```rust
use std::io;

let mut line = String::new();          // an empty, growable text buffer
io::stdin()
    .read_line(&mut line)              // appends the typed text INCLUDING the '\n'
    .expect("failed to read stdin");   // read_line returns an io::Result
```

- `String` is an owned, heap-allocated, growable UTF-8 string. `String::new()` starts empty.
- `&mut line` lends the buffer to `read_line` so it can write into it (chapter 4 explains `&mut`).
- `read_line` can fail (closed pipe, invalid UTF-8), so it returns a `Result`. `.expect("…")` crashes with that message on error. Fine for a first program; chapter 9 shows better ways.

```eng
On the ESP32-C3 there is no keyboard: **"stdin" is a serial port.** The SuperMini's USB-C port is the chip's built-in USB-Serial-JTAG, and the console can also run on UART0. With `esp-idf-svc` (std) `io::stdin()` reads from that console. With bare-metal `esp-hal` you read bytes from the `Uart` / `UsbSerialJtag` driver yourself and collect them until `\n`.
```

---

# `trim`, then `parse`

What arrives from a terminal is rarely clean: `"  2.50\r\n"`. Windows terminals send `\r\n`, people type spaces.

```visual
{
  "type": "bindings",
  "title": "From raw serial text to a number",
  "code": "let line = String::from(\"  2.50\\r\\n\");\nlet text = line.trim();\nlet reading: f32 = text.parse().unwrap();\nlet bad = \"2,6\".parse::<f32>();",
  "steps": [
    { "line": 0, "slots": [{ "name": "line", "type": "String", "value": "\"  2.50\\r\\n\"" }], "note": "What read_line gave us: spaces, the number, carriage return, newline." },
    { "line": 1, "slots": [{ "name": "line", "type": "String", "value": "\"  2.50\\r\\n\"" }, { "name": "text", "type": "&str", "value": "\"2.50\" (view into line)" }], "note": "trim() removes leading and trailing whitespace, including \\r and \\n. It returns a view (&str) into the same text: no copy." },
    { "line": 2, "slots": [{ "name": "line", "type": "String", "value": "\"  2.50\\r\\n\"" }, { "name": "text", "type": "&str", "value": "\"2.50\"" }, { "name": "reading", "type": "f32", "value": "2.5" }], "note": "parse() turns text into any type that implements FromStr. The annotation `: f32` tells it which one." },
    { "line": 3, "slots": [{ "name": "line", "type": "String", "value": "\"  2.50\\r\\n\"" }, { "name": "text", "type": "&str", "value": "\"2.50\"" }, { "name": "reading", "type": "f32", "value": "2.5" }, { "name": "bad", "type": "Result<f32, ParseFloatError>", "value": "Err(invalid float literal)", "error": true }], "note": "A decimal comma is not a float. parse() doesn't crash: it returns Err, and you decide what to do." }
  ]
}
```

`parse::<f32>()` with `::<>` is the **turbofish**: the same as annotating the variable, written on the call instead.

---

# `Result` and `match`

`parse` returns `Result<f32, ParseFloatError>`: either `Ok(value)` or `Err(error)`. A `match` handles both, and the compiler insists you handle **every** case.

```rust
let reading: f32 = match line.trim().parse() {
    Ok(v) => v,
    Err(_) => {
        println!("  invalid input, try again");
        continue;            // back to the top of the loop
    }
};
```

- `Ok(v) => v`: the pattern unpacks the value and the arm returns it, so `match` is an expression like `if`.
- `Err(_)`: `_` means "I don't care which error".

Watch out: `"nan"`, `"inf"` and `"-infinity"` **are** valid floats for `parse`. A sensor wizard must reject them separately with `v.is_finite()`.

```why
In C, `atof("2,6")` silently returns `2.0` and `atoi("abc")` returns `0`. That's a calibration done with a wrong number and nobody notices. In Rust a failed parse is a **value you can't ignore**.
```

---

# Comparing: `Ordering`

```rust
use std::cmp::Ordering;

match guess.cmp(&secret_number) {       // integers: cmp
    Ordering::Less => println!("Too small!"),
    Ordering::Greater => println!("Too big!"),
    Ordering::Equal => println!("You win!"),
}
```

`Ordering` is an **enum** with exactly three variants: `Less`, `Equal`, `Greater`.

Floats have no `cmp`, only `partial_cmp`, which returns `Option<Ordering>`: `NaN` is not less than, equal to or greater than anything. And a measurement is never *exactly* equal to its target, so we write our own comparison **with a tolerance**:

```rust
fn compare_reading(measured: f32, target: f32, tol: f32) -> Ordering {
    if measured < target - tol { Ordering::Less }
    else if measured > target + tol { Ordering::Greater }
    else { Ordering::Equal }           // inside the tolerance band
}
```

```eng
That's an acceptance band from a test spec: 2.500 kg ± 0.05 kg. Inside the band counts as "equal"; outside, the sign of the deviation tells the wizard which way to adjust.
```

---

# Loop until valid

```rust
use std::io::{self, Write};   // Write brings .flush() into scope

loop {
    print!("Enter the reading: ");
    io::stdout().flush().unwrap();

    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("stdin");

    if line.trim() == "q" { break; }                   // operator aborts

    let reading: f32 = match line.trim().parse() {
        Ok(v) => v,
        Err(_) => { println!("  invalid input"); continue; }
    };

    match compare_reading(reading, 2.5, 0.05) {
        Ordering::Less => println!("  too low"),
        Ordering::Greater => println!("  too high"),
        Ordering::Equal => { println!("  ok"); break; }
    }
}
```

`continue` skips to the next iteration; `break` leaves the loop. `let mut line` is inside the loop, so every iteration starts with a fresh, empty buffer. (`read_line` *appends*, so reusing one buffer needs `line.clear()`.)

---

# Testable wizards: separate I/O from logic

`stdin` is hard to test automatically. So split the program:

- **I/O shell**: reads lines from the UART / stdin and prints replies. Tiny, boring.
- **Logic core**: pure functions that take text and return decisions. You test these on the PC.

```rust
// the core works on ANY sequence of lines…
pub fn run_wizard(lines: &[&str], target: f32, tol: f32) -> Result<usize, &'static str>

// …so a test can feed it a scripted operator session:
run_wizard(&["2.31", "2,6", "2.52"], 2.5, 0.05)   // == Ok(3)
```

`&[&str]` is "a list of text lines": a slice, coming in chapter 4. `for line in lines { … }` walks through it.

```why
On a real device the same `run_wizard` logic runs unchanged; only the shell differs (`read_line` on the PC, a UART line reader on the ESP32). This is the hardware-abstraction idea you will see again and again.
```

---

# Recap

- `let mut line = String::new(); io::stdin().read_line(&mut line)` reads one line, `\n` included.
- `line.trim()` strips whitespace and `\r\n`; `.parse::<T>()` returns `Result<T, E>`.
- `match` on `Ok(v)` / `Err(_)` handles bad input without crashing. `nan` and `inf` parse fine, so check `is_finite()`.
- `Ordering::{Less, Equal, Greater}`: integers have `cmp`, floats only `partial_cmp`. Measurements need a tolerance band.
- `loop` + `continue` + `break` = keep asking until the input is valid.
- On the ESP32-C3, stdin is a serial port. Keep the logic in pure functions and test it on the PC.

**Task:** parse operator input, compare readings against a tolerance band, and run a whole calibration session from scripted input lines.
