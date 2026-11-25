# Structs: one value, many named parts

A brushed DC motor is described by a handful of datasheet numbers. A **struct** groups them into one type:

```rust
struct DcMotor {
    r_ohm: f32, // armature resistance
    l_h: f32,   // armature inductance
    ke: f32,    // back-EMF constant, V·s/rad
    kt: f32,    // torque constant, N·m/A
    j: f32,     // rotor inertia, kg·m²
    b: f32,     // viscous friction, N·m·s/rad
}
```

- `struct Name { field: Type, … }`: every field has a name and a type.
- Type names are `CamelCase`, field names `snake_case`.
- Defining the struct creates no value yet. It's the drawing, not the part.

```why
Six loose `f32` parameters are easy to mix up: was it `(r, l, ke, kt)` or `(r, ke, l, kt)`? A struct gives each number a **name** that travels with it. Functions take one `&DcMotor` instead of six floats, and adding a seventh parameter later doesn't touch every call site.
```

```book
[5.1 Defining and Instantiating Structs](https://doc.rust-lang.org/book/ch05-01-defining-structs.html) · [5.2 An Example Program Using Structs](https://doc.rust-lang.org/book/ch05-02-example-structs.html)
```

---

# Creating and using an instance

```rust
let mut motor = DcMotor {
    r_ohm: 2.0,
    l_h: 0.001,
    ke: 0.01,
    kt: 0.01,
    j: 1e-6,
    b: 1e-6,     // order doesn't matter, but EVERY field must be given
};

let tau_e = motor.l_h / motor.r_ohm;   // dot syntax reads a field
motor.r_ohm = 2.4;                     // winding warmed up: needs `let mut`
```

- Leaving out a field is a compile error (`E0063: missing field`). There's no "uninitialised" struct.
- Mutability belongs to the **whole binding**. You can't mark only one field `mut`.

**Field init shorthand:** when a variable has the same name as the field, write it once:

```rust
fn motor_from_datasheet(r_ohm: f32, l_h: f32, k: f32, j: f32, b: f32) -> DcMotor {
    DcMotor { r_ohm, l_h, ke: k, kt: k, j, b }   // r_ohm means r_ohm: r_ohm
}
```

---

# Struct update syntax: a variant of an existing value

Same motor, but now with a flywheel on the shaft. Copy everything, change one field:

```rust
let loaded = DcMotor {
    j: motor.j + 4e-6,   // the field that changes
    ..motor              // all other fields come from `motor`
};
```

- `..base` must come **last**.
- It works like an assignment per field: `Copy` fields (like `f32`) are copied, so `motor` stays usable. A non-`Copy` field such as a `String` would be **moved**, and `motor` would be partially moved afterwards (chapter 4 rules).

```eng
In SI units, **Kt = Ke** for an ideal DC motor: N·m/A and V·s/rad are the same unit, because electrical power in (`E·i = Ke·ω·i`) equals mechanical power out (`T·ω = Kt·i·ω`). That's why `motor_from_datasheet` takes a single `k`.
```

---

# Tuple structs: units the compiler checks

A tuple struct has fields without names. With **one** field it's the classic **newtype**:

```rust
struct Volts(f32);
struct Amps(f32);
struct RadPerSec(f32);
struct Millis(u32);

fn stall_current(m: &DcMotor, v: Volts) -> Amps {
    Amps(v.0 / m.r_ohm)        // .0 = the first (only) field
}

stall_current(&motor, Volts(12.0));    // ✅
stall_current(&motor, Amps(12.0));     // ❌ E0308: expected `Volts`, found `Amps`
stall_current(&motor, 12.0);           // ❌ a bare f32 isn't a voltage either
```

`Volts` and `Amps` both hold an `f32`, but they're **different types**. And they cost nothing: `size_of::<Volts>() == size_of::<f32>()`, and the wrapper disappears in the machine code.

```why
In 1999 the Mars Climate Orbiter was lost because one team's software produced impulse in pound-force·seconds and another read it as newton·seconds. With newtypes, mixing units becomes a **type error you see before flashing**, not a crater. Embedded crates use the same trick for time: `fugit::MillisDurationU32`, `embassy_time::Duration`.
```

---

# Unit structs and `#[derive(Debug)]`

A **unit struct** has no fields at all: `struct Gpio8;`. It takes **0 bytes** and exists only as a type. Embedded HALs use them as *tokens*: owning a `Gpio8` value proves you own that pin, and nobody else can drive it.

Printing a struct needs a formatter. Ask the compiler to write one:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Volts(f32);

#[derive(Debug)]
struct SensorReading { t: Millis, speed: RadPerSec, current: Amps }

println!("{:?}", reading);     // SensorReading { t: Millis(1500), speed: … }
println!("{reading:#?}");      // pretty-printed, one field per line
dbg!(&reading);                // file:line + value, printed to stderr
```

- `Debug`: `{:?}` printing. Deriving it requires every field type to be `Debug` too, so `Millis`, `RadPerSec` and `Amps` need the derive as well. `PartialEq`: `==` between two values. `Clone, Copy`: pass by value and keep using the original, like a plain `f32` (more in chapter 10).
- `Display` (`{}`) is never derived, because there's no single "right" human format.

```eng
On the ESP32-C3 there's no `println!` to a terminal by default. You'll use `defmt` over a debug probe or `esp-println` over USB-serial, with the same derive idea: `#[derive(defmt::Format)]`.
```

---

# Memory layout: what the struct looks like in RAM

```rust
use std::mem::size_of;

struct Packet  { flag: u8, value: u32, crc: u8 }
#[repr(C)]
struct PacketC { flag: u8, value: u32, crc: u8 }

size_of::<Packet>()   // 8:  Rust may reorder fields → value, flag, crc, 2 bytes padding
size_of::<PacketC>()  // 12: C order → flag, 3 pad, value, crc, 3 pad
size_of::<DcMotor>()  // 24: six f32, no padding
size_of::<Volts>()    // 4:  a newtype costs nothing
size_of::<Gpio8>()    // 0:  a unit struct is free
```

- By default (`repr(Rust)`) the compiler **may reorder** fields to reduce padding. You don't get a guaranteed layout.
- `#[repr(C)]` fixes the declaration order and C alignment rules. Use it when the bytes must match something outside Rust: a C library, a DMA descriptor, or a memory-mapped register block.

```eng
A PAC (peripheral access crate) describes each peripheral as a `#[repr(C)]` struct of registers placed at a fixed address. The struct layout **is** the datasheet's register map. You'll meet that in chapter 7.
```

---

# The motor model, in code

Armature circuit and shaft, as two coupled first-order equations:

- electrical: `L·di/dt = V − R·i − Ke·ω`
- mechanical: `J·dω/dt = Kt·i − b·ω`

Forward Euler turns them into a step function. Both derivatives use the **old** state:

```rust
struct MotorState { current: Amps, speed: RadPerSec }

let di = (v.0 - m.r_ohm * s.current.0 - m.ke * s.speed.0) / m.l_h;
let dw = (m.kt * s.current.0 - m.b * s.speed.0) / m.j;
MotorState {
    current: Amps(s.current.0 + di * dt_s),
    speed: RadPerSec(s.speed.0 + dw * dt_s),
}
```

At steady state both derivatives are zero. Solving gives `ω_ss = Kt·V / (R·b + Kt·Ke)`, the no-load speed, and with `ω = 0` you get the stall current `V / R`.

Time constants of the demo motor: electrical `L/R = 0.5 ms`, mechanical `≈ J·R/(Kt·Ke) ≈ 20 ms`. Euler needs `dt` well below the faster one, so the test uses `dt = 0.1 ms`.

---

# Recap

- `struct S { a: T, … }` groups named fields. Create a value with `S { a: …, … }` and give every field.
- Field init shorthand `S { a, b }`; update syntax `S { a: new, ..old }` (`..old` last; non-`Copy` fields move).
- Tuple struct `struct Volts(f32);`, accessed with `.0`. **Newtypes make units part of the type at zero cost.**
- Unit struct `struct Gpio8;` is a zero-size type used as a marker or token.
- `#[derive(Debug)]` for `{:?}` / `dbg!`. `repr(Rust)` may reorder fields; `#[repr(C)]` fixes the layout for hardware and FFI.

**Task:** build a `DcMotor` with field init shorthand, add a flywheel with update syntax, compute stall current and no-load speed with unit newtypes, handle a wrapping millisecond timer, and write the Euler step. The test runs your motor and plots its step response.
