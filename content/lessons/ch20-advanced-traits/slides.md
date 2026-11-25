# Associated types: one output per implementation

```rust
pub trait Sensor {
    type Output;                        // chosen by each implementor
    fn read(&mut self) -> Self::Output;
}

impl Sensor for ShuntMonitor { type Output = Amps;  /* … */ }
impl Sensor for Thermistor   { type Output = f32;   /* … */ }

fn read_n<S: Sensor>(s: &mut S, n: usize) -> Vec<S::Output> { /* … */ }
```

Why not a generic `trait Sensor<T>`? Then one type could implement `Sensor<Amps>` **and** `Sensor<f32>`, and every call would need a type annotation to pick one. An associated type says: **for this sensor there is exactly one output type**. `Iterator::Item` works the same way.

```why
In embedded-hal, `ErrorType::Error` is an associated type: each driver has one error type, and generic code can still name it as `T::Error`.
```

```book
[20.2 Advanced Traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)
```

---

# Operator overloading and default type parameters

The `+` operator is the trait `std::ops::Add`:

```rust
trait Add<Rhs = Self> {                 // default: right side has the same type
    type Output;
    fn add(self, rhs: Rhs) -> Self::Output;
}

impl Add for Volts {                    // Rhs = Volts (the default)
    type Output = Volts;
    fn add(self, rhs: Volts) -> Volts { Volts(self.0 + rhs.0) }
}

impl Mul<Amps> for Volts {              // Rhs = Amps, explicitly
    type Output = Watts;
    fn mul(self, i: Amps) -> Watts { Watts(self.0 * i.0) }
}
```

`Rhs` is a **generic parameter** (many right-hand sides possible: `Volts * Amps`, `Volts * f32`). `Output` is an **associated type** (one result for each pair).

---

# Units the compiler checks

```rust
let i = Volts(3.3) / Ohms(330.0);       // Amps(0.01)
let p = Volts(12.0) * Amps(1.5);        // Watts(18.0)

let oops = Volts(3.3) + Amps(0.01);
// ❌ error[E0308]: mismatched types: expected `Volts`, found `Amps`

let wrong: Watts = Volts(5.0) / Ohms(10.0);
// ❌ error[E0308]: expected `Watts`, found `Amps`
```

Each newtype is a one-field wrapper around an `f32` (add `#[repr(transparent)]` if you need the exact same layout, e.g. for FFI): **zero cost** at run time, the same machine code as plain floats. Only the compiler sees the units.

```eng
NASA lost the Mars Climate Orbiter in 1999 because one module produced pound-force seconds and another expected newton seconds. Unit newtypes turn that whole class of bug into a compile error. Crates like `uom` take this further with full dimensional analysis.
```

---

# Same method name in two traits

```rust
struct Bme280 { /* temperature + pressure sensor */ }
impl Thermometer for Bme280 { fn read(&self) -> f32 { 21.5 } }
impl Barometer   for Bme280 { fn read(&self) -> f32 { 1013.2 } }

let s = Bme280 {};
// s.read();                           ❌ E0034: multiple applicable items
Thermometer::read(&s);                 // ✅ pick the trait
<Bme280 as Barometer>::read(&s);       // ✅ fully qualified syntax
```

`<Type as Trait>::item` is needed for associated functions **without `self`**, where Rust has no value to infer the type from.

**Supertraits** require another trait first:

```rust
trait Labelled: std::fmt::Display {    // anything Labelled must be Display
    fn label(&self) -> String { format!("[{self}]") }
}
```

---

# Newtype pattern and type aliases

**Orphan rule:** you may implement a trait for a type only if the trait *or* the type is yours. `impl Display for Vec<f32>` is not allowed. Wrap it:

```rust
struct Waveform(Vec<f32>);              // a newtype: your type now
impl fmt::Display for Waveform { /* min/max/mean summary */ }
```

**Type alias**: a second name for the **same** type, no new checks:

```rust
type Conversion = fn(f32) -> f32;
type Result<T> = core::result::Result<T, I2cError>;  // like std::io::Result
type Millivolts = f32;                  // ⚠ no protection: a Millivolts is just an f32
```

| | newtype `struct V(f32)` | alias `type V = f32` |
|---|---|---|
| new type for the compiler | yes | no |
| can add trait impls | yes | no |
| use | units, orphan rule, hide internals | shorten long types |

```book
[20.3 Advanced Types](https://doc.rust-lang.org/book/ch20-03-advanced-types.html)
```

---

# The never type `!` and dynamically sized types

`!` is the type of expressions that **never produce a value**: `panic!`, `loop {}` without `break`, `continue`, `std::process::exit`. It converts to any type, so this compiles:

```rust
let i: Amps = if r.0 > 0.0 { v / r } else { halt("short circuit") };

#[esp_hal::main]
fn main() -> ! {                        // firmware never returns
    loop { /* measure, decide, act */ }
}
```

**Dynamically sized types** (DSTs) have no size known at compile time: `str`, `[f32]`, `dyn Trait`. They always live behind a pointer that also stores the length or vtable: `&str`, `&[f32]`, `Box<dyn Sensor>`. Generics have an implicit `T: Sized` bound; write `T: ?Sized` to accept DSTs too.

---

# Function pointers vs closures

```rust
fn celsius_to_kelvin(c: f32) -> f32 { c + 273.15 }

let table: [(&str, fn(f32) -> f32); 2] = [
    ("C->K", celsius_to_kelvin),
    ("V->mV", |v| v * 1000.0),          // non-capturing closure → fn pointer
];

let gain = 2.5;
let f: fn(f32) -> f32 = |x| x * gain;   // ❌ captures `gain`: not a fn pointer
let g: Box<dyn Fn(f32) -> f32> = Box::new(move |x| x * gain);  // ✅
```

- `fn(f32) -> f32` is a **type**: a plain code address, `Copy`, fits in a `const` table. It implements `Fn`, `FnMut` and `FnOnce`, so it works anywhere a closure is accepted.
- A closure that **captures** state is its own anonymous type. Return it with `impl Fn(f32) -> f32` or `Box<dyn Fn…>`.

```eng
A table of function pointers is how hardware dispatches: the RISC-V interrupt vector table on the ESP32-C3, or a serial command parser mapping `"CAL"` to `fn calibrate()`. No heap needed.
```

```book
[20.4 Advanced Functions and Closures](https://doc.rust-lang.org/book/ch20-04-advanced-functions-and-closures.html)
```

---

# Recap

- **Associated type** (`type Output`): one per implementation. **Generic parameter** (`Rhs`): many possible.
- Operators are traits in `std::ops`. `Add<Rhs = Self>` uses a default type parameter.
- Newtypes give zero-cost units and get around the orphan rule. Type aliases only rename.
- `<T as Trait>::f()` picks between same-named items. Supertraits: `trait A: B`.
- `!` never returns (`fn main() -> !`). DSTs live behind pointers; `?Sized` opts in.
- `fn(f32) -> f32` is a code pointer; capturing closures need `impl Fn` or `Box<dyn Fn>`.

**Task:** a physical-units system with operator overloads (V/R = I, V·I = P), a `Sensor` trait with an associated `Output`, a table of `fn` pointers for unit conversions, and a `halt() -> !`.
