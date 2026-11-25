# Is Rust object-oriented?

The book checks the three classic OOP features:

| feature | in Rust |
|---|---|
| **Objects** = data + behaviour | ✅ structs/enums with `impl` blocks |
| **Encapsulation** | ✅ fields are private by default; only `pub` methods are the interface |
| **Inheritance** | ❌ no struct inherits from another. Instead: **default trait methods** (code reuse) and **trait objects** (polymorphism) |

```rust
pub struct MovingAverage {
    window: [f32; 8],     // private: callers can't break the invariant
    sum: f32,
    idx: usize,
}
impl MovingAverage {
    pub fn push(&mut self, x: f32) -> f32 { /* keeps sum in sync with window */ }
}
```

```why
Encapsulation lets you change the inside (a running sum instead of re-summing, fixed-point instead of `f32`) without touching any caller. That matters when the same filter runs on the PC test bench and on the MCU.
```

```book
[18.1 Characteristics of Object-Oriented Languages](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html) · [18.2 Using Trait Objects to Abstract over Shared Behavior](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) · [18.3 Implementing an Object-Oriented Design Pattern](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html)
```

---

# Trait objects: one list, many types

A `Vec<T>` holds one type. A sensor bus holds **different** devices. Put them behind a pointer to the trait:

```rust
pub trait Sensor {
    fn name(&self) -> &str;
    fn read(&mut self) -> f32;
    fn unit(&self) -> &str { "V" }        // default method: shared code
}

let mut bus: Vec<Box<dyn Sensor>> = vec![
    Box::new(Thermistor { name: "t_core".into(), celsius: 37.0, drift_per_read: 0.0 }),
    Box::new(Photodiode { name: "ppg_led".into(), volts: 1.2 }),
];
for s in bus.iter_mut() {
    println!("{}: {:.1} {}", s.name(), s.read(), s.unit());
}
```

- `dyn Sensor` = "some type that implements `Sensor`, decided at **runtime**".
- It's unsized, so it always sits behind a pointer: `Box<dyn Sensor>`, `&dyn Sensor`, `&mut dyn Sensor`.
- New sensor types can be added **without changing the bus code**, even from another crate.

---

# How it works: fat pointers and vtables

```text
Box<dyn Sensor>  =  ┌──────────────┐        ┌─────────────────────┐
  (16 bytes on      │ data ptr ────┼──────► │ Thermistor { … }    │  (heap)
   64-bit, 8 on     │ vtable ptr ──┼──┐     └─────────────────────┘
   the C3)          └──────────────┘  │     ┌─────────────────────┐
                                      └───► │ size, align, drop   │  (one per type,
                                            │ name  → Thermistor::name │  in flash)
                                            │ read  → Thermistor::read │
                                            │ unit  → Thermistor::unit │
                                            └─────────────────────┘
```

A call `s.read()` loads the function pointer from the vtable and calls it: **dynamic dispatch**.

```eng
That's exactly a **C driver table**: `struct sensor_ops { float (*read)(void*); … }` plus a `void*` to the device. Rust builds the table for you and type-checks every entry. Linux device drivers, Zephyr's `device` API and HAL "ops" structs all use this pattern.
```

---

# Static vs dynamic dispatch

```rust
// static: one copy compiled per concrete type (monomorphisation)
fn average_reading<S: Sensor + ?Sized>(s: &mut S, n: u32) -> f32 { … }

// dynamic: one copy, calls through the vtable
fn poll_all(bus: &mut [Box<dyn Sensor>]) -> Vec<String> { … }
```

| | generics `<S: Sensor>` | trait objects `dyn Sensor` |
|---|---|---|
| decided | compile time | runtime |
| call cost | direct call, **inlinable** | indirect call, not inlined |
| code size | one copy per type | one copy |
| mixed types in one `Vec` | ❌ | ✅ |
| heap | no | `Box` needs an allocator (`&dyn` doesn't) |

`?Sized` relaxes the default "S has a known size" bound, so `S` can also be `dyn Sensor` itself.

On an MCU, prefer generics in the hot path (the 10 kHz control loop) and `&dyn` where flexibility matters more than a few cycles (configuration, UI, logging).

---

# Dyn compatibility (object safety)

Not every trait can become `dyn Trait`. The vtable needs one concrete function per method, so a trait is **dyn compatible** only if its methods:

- don't return `Self` (the size of `Self` is unknown behind `dyn`)
- have no generic type parameters (infinitely many versions)
- take `self` through a pointer type (`&self`, `&mut self`, `self: Box<Self>`, …)

```rust
trait Calibrate {
    fn calibrated(&self) -> Self;            // returns Self
    fn read_as<T: From<f32>>(&mut self) -> T; // generic method
}
let s: Box<dyn Calibrate>;  // ❌ error[E0038]: the trait `Calibrate` is not dyn compatible

trait Calibrate2 {
    fn calibrated(&self) -> Self where Self: Sized;   // ✅ excluded from the vtable
}
```

`Clone` isn't dyn compatible (`clone` returns `Self`), which is why `Box<dyn Sensor>` can't simply be cloned.

---

# The state pattern

A recording workflow on a patient monitor: **Idle → Recording → Review → Idle**. Each state is its own type; the transitions live **in the states**:

```rust
pub trait State {
    fn name(&self) -> &'static str;
    fn next(self: Box<Self>, event: Event) -> Box<dyn State>;   // consumes the old state
}

impl State for Recording {
    fn name(&self) -> &'static str { "Recording" }
    fn next(self: Box<Self>, event: Event) -> Box<dyn State> {
        match event {
            Event::Stop => Box::new(Review),
            Event::Discard => Box::new(Idle),
            _ => self,                      // stay
        }
    }
}

pub struct Recorder { state: Option<Box<dyn State>> }
impl Recorder {
    pub fn handle(&mut self, e: Event) {
        if let Some(s) = self.state.take() {     // move the Box out of &mut self
            self.state = Some(s.next(e));
        }
    }
}
```

`self: Box<Self>` takes ownership of the old state, so a stale state can't be used after a transition. `Option` + `take()` is the trick that lets you move out of a `&mut self` field.

---

# State pattern vs. an enum

```rust
enum RecState { Idle, Recording { samples: Vec<i16> }, Review { samples: Vec<i16> } }

fn next(s: RecState, e: Event) -> RecState {
    match (s, e) {
        (RecState::Idle, Event::Start) => RecState::Recording { samples: Vec::new() },
        (RecState::Recording { samples }, Event::Stop) => RecState::Review { samples },
        (s, _) => s,
    }
}
```

| | `Box<dyn State>` | `enum` + `match` |
|---|---|---|
| add a **state** | add a type, no other code changes | edit every `match` |
| add an **event/operation** | edit every state type | one new `match` |
| see all transitions | spread over files | **one table** |
| heap / `no_std` | needs `Box` | no allocation, `const`-friendly |

For firmware state machines (infusion pump, bootloader, BLE link) the **enum** is usually the better choice: no heap, and the compiler checks that every case is handled. The book's third option, **encoding states as types** (`Recording::stop(self) -> Review`), turns invalid transitions into compile errors, a pattern embedded HALs use for pin modes (`Pin<Input>` → `Pin<Output>`).

---

# Recap

- Rust has objects and encapsulation, and replaces inheritance with traits (default methods) and trait objects.
- `Box<dyn Trait>` / `&dyn Trait` = data pointer + vtable pointer → **dynamic dispatch**, mixed types in one collection.
- Generics = static dispatch: faster, inlinable, one copy per type. `?Sized` lets a generic accept `dyn Trait` too.
- Dyn compatible traits: no `-> Self`, no generic methods (or mark them `where Self: Sized`).
- State pattern: `fn next(self: Box<Self>, …) -> Box<dyn State>`, `Option::take()` in the context. Enums are the common alternative.

**Task:** implement two sensors, build sensors from a runtime config, poll a `Vec<Box<dyn Sensor>>` bus that includes third-party plug-ins, and write a recorder workflow with the state pattern.
