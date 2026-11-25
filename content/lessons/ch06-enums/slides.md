# Enums: a value is exactly one of several variants

An infusion pump is always in **one** state. An `enum` lists them:

```rust
enum AlarmKind {
    Occlusion,   // line blocked: pressure too high
    AirInLine,   // bubble detector triggered
    DoorOpen,
    LowBattery,
}
```

```rust
let a = AlarmKind::Occlusion;   // variants live in the enum's namespace
```

In C you'd write `#define STATE_IDLE 0` and keep the rate, the remaining volume and the alarm code in separate variables. Then nothing stops `state == IDLE` while `alarm_code == 3`, or a state value of `7` that means nothing.

```why
An enum makes **invalid states unrepresentable**. A Rust `AlarmKind` can't hold a fifth, undefined value, and (next slide) data that only makes sense in one state lives *inside* that state. A whole class of "impossible combination" bugs can't be written at all.
```

```book
[6.1 Defining an Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html)
```

---

# Variants can carry data

```rust
enum PumpState {
    Idle,                              // no data
    Priming { remaining_ml: f32 },     // named fields, like a struct
    Infusing { rate_ml_h: f32 },
    Alarm(AlarmKind),                  // unnamed field, like a tuple struct
}

let s = PumpState::Infusing { rate_ml_h: 125.0 };
let a = PumpState::Alarm(AlarmKind::AirInLine);
```

- The infusion rate exists **only** while infusing. In `Idle` there is no rate to read by mistake.
- Each variant name is also a constructor: `PumpState::Alarm` behaves like a function `fn(AlarmKind) -> PumpState`.
- One enum type for all variants, so one function can take "any pump state".

The book's alternative, one struct per state, would give you four unrelated types. You couldn't put them in one variable or one function parameter.

---

# Methods on enums, and a first look at `match`

Enums get `impl` blocks just like structs. To look *inside* a variant, use `match` (all the details are in the next lesson):

```rust
impl PumpState {
    fn motor_running(&self) -> bool {
        match self {
            PumpState::Idle => false,
            PumpState::Priming { .. } => true,          // `..` = ignore the fields
            PumpState::Infusing { rate_ml_h } => *rate_ml_h > 0.0,
            PumpState::Alarm(_) => false,
        }
    }
}
```

- Each `pattern => expression` is an **arm**. The first matching arm wins, and its value is the result.
- `{ rate_ml_h }` binds the field to a variable. With `&self` you get a reference, hence `*rate_ml_h`.
- The compiler checks that **every variant is handled**. Add a `Paused` variant and this function stops compiling until you decide what it means.

For simple yes/no checks, deriving `PartialEq` lets you compare whole values: `state == PumpState::Idle`.

---

# `Option<T>`: Rust has no null

```rust
enum Option<T> {   // in the standard library, always in scope
    None,
    Some(T),
}
```

A pressure sensor can drop out. Instead of a magic value (`-1`, `NaN`, `0xFFFF`) that someone forgets to check, the type says "maybe":

```rust
let last_valid: Option<f32> = None;        // no good reading yet
let last_valid = Some(42.5);               // kPa

let p: f32 = last_valid + 1.0;             // ❌ E0369: cannot add `{float}` to `Option<f32>`
```

You **can't use** an `Option<f32>` as an `f32`. To get at the number you must handle the `None` case, so forgetting is a compile error, not a wrong dose.

```why
Tony Hoare called the null reference his "billion-dollar mistake". In C firmware, `NULL` and sentinel values are the classic source of crashes and of silently wrong numbers. `Option` makes absence explicit in the **type**, and the compiler makes you deal with it.
```

---

# Getting the value out of an `Option`

```rust
match last_valid {
    Some(p) => format!("{p:.1} kPa"),
    None => String::from("--- kPa"),
}

last_valid.unwrap_or(0.0)        // value, or a default
last_valid.is_some()             // bool
last_valid.unwrap()              // value, or PANIC on None
```

- `Option` is just an enum, so `match` works. `Some(p)` binds the inner value to `p`.
- `unwrap()` crashes on `None`. In tests it's fine. On a medical device, a panic is a reset, so handle `None` on purpose.
- `Option<T>` works for any `T`: `Option<AlarmKind>` for "maybe an alarm", `Option<u32>` from `checked_add` (chapter 3).

```eng
**Hold-last-valid** is a classic sensor-fusion rule: if a reading is out of range (open wire, saturated ADC), keep showing the last good one, and once you have no good value at all, show `---` rather than a made-up number. `Option<f32>` encodes exactly that: `Some(last good)` or `None`.
```

---

# Memory: enums are compact

```rust
use std::mem::size_of;

size_of::<AlarmKind>()          // 1 byte: just the tag
size_of::<PumpState>()          // 8: tag + the largest variant (an f32), aligned
size_of::<Option<f32>>()        // 8: tag + f32
size_of::<Option<&u8>>()        // 8: same as &u8! None is stored as the null address
size_of::<Option<AlarmKind>>()  // 1: None uses an unused tag value
```

An enum is a **tagged union**: a discriminant plus room for the biggest variant. The compiler also uses invalid bit patterns ("niches") to store `None` for free.

C-style enums can have explicit values. That's useful for protocol and register codes:

```rust
#[repr(u8)]
enum AlarmCode { Occlusion = 1, AirInLine = 2, DoorOpen = 3, LowBattery = 4 }

let byte = AlarmCode::AirInLine as u8;   // 2
```

Going the other way (`u8` → enum) can fail, because `7` is no alarm. So it returns an `Option`, which is your first task.

---

# Recap

- `enum` = exactly one of several variants. Variants can carry no data, tuple data or named fields.
- Data that only exists in one state lives inside that variant. **Make invalid states unrepresentable.**
- `impl` blocks work on enums. `match` looks inside, and must cover every variant.
- `Option<T>` = `Some(T)` or `None`. No null, no sentinel values; you can't use it as a `T` without handling `None`.
- Enums are tagged unions; `Option<&T>` costs nothing extra. `#[repr(u8)]` + `as u8` for wire codes.

**Task:** decode alarm bytes into `Option<AlarmKind>`, validate a rate into `Option<PumpState>`, write two methods on `PumpState`, and build a hold-last-valid pressure filter with `Option<f32>`.
