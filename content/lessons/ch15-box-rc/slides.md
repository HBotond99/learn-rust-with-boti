# `Box<T>`: one value on the heap

```rust
let frame: Box<[u8]> = vec![0u8; 320 * 240].into_boxed_slice();   // a 320×240 image buffer
let moved = frame;                                     // copies 8 bytes (a pointer), not 75 KB
```

- `Box<T>` owns a `T` on the **heap**. The box itself is just a pointer on the stack.
- When the box goes out of scope, the heap memory is freed. No `free()`, no leak, no double free.
- Use it for: values too big for the stack, **recursive types**, and **trait objects** (`Box<dyn Trait>`).

```why
Smart pointers are ordinary structs that **own** a resource and implement `Deref` (act like a reference) and `Drop` (clean up). The same pattern that frees heap memory also switches a motor off or releases a bus lock, and it's checked by the compiler.
```

```book
[15.0 Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) · [15.1 Box](https://doc.rust-lang.org/book/ch15-01-box.html)
```

---

# Recursive types need a `Box`

A signal-processing chain as an expression tree: `0.8·x + 0.3·x·x + 0.1`.

```rust
enum Expr {
    Const(f32),
    Input,
    Add(Expr, Expr),        // ❌ error[E0072]: recursive type `Expr` has infinite size
}
```

The compiler must know `size_of::<Expr>()`. An `Add` containing two `Expr`s, each of which may contain an `Add`… has no finite size. A `Box` has a fixed size (one pointer), so it breaks the cycle:

```rust
enum Expr {
    Const(f32),
    Input,
    Add(Box<Expr>, Box<Expr>),      // ✅ 2 pointers
    Mul(Box<Expr>, Box<Expr>),
    Gain(f32, Box<Expr>),
}

fn eval(e: &Expr, x: f32) -> f32 {
    match e {
        Expr::Const(c) => *c,
        Expr::Input => x,
        Expr::Add(a, b) => eval(a, x) + eval(b, x),   // &Box<Expr> auto-derefs to &Expr
        /* … */
    }
}
```

To take the value **out** of a box, dereference it: `let inner: Expr = *boxed;`.

---

# `Deref`: acting like a reference

`*` follows a pointer. Implement `Deref` and your type works with `*`, with methods of the target, and with **deref coercion**:

```rust
use std::ops::{Deref, DerefMut};

pub struct SampleBuf { data: Box<[f32]> }      // allocated once, fixed length

impl Deref for SampleBuf {
    type Target = [f32];
    fn deref(&self) -> &[f32] { &self.data }
}
impl DerefMut for SampleBuf {
    fn deref_mut(&mut self) -> &mut [f32] { &mut self.data }
}

let mut buf = SampleBuf::zeroed(256);
buf[0] = 1.0;                 // IndexMut through DerefMut
let n = buf.len();            // a slice method
let e = rms(&buf);            // &SampleBuf → &[f32] coerced automatically
```

```book
[15.2 Deref](https://doc.rust-lang.org/book/ch15-02-deref.html)
```

---

# `Drop`: RAII for hardware

`drop` runs **automatically** when the owner goes out of scope, including on early `return`, `?` and panic unwinding.

```rust
pub struct MotorGuard<'a> { pwm: &'a mut Pwm }

impl Drop for MotorGuard<'_> {
    fn drop(&mut self) {
        self.pwm.set_duty(0);         // motor off, whatever happened
    }
}

fn run_dose(pwm: &mut Pwm) -> Result<(), Fault> {
    let _motor = MotorGuard::start(pwm);
    check_occlusion()?;               // early return → motor off
    pump_ml(2.5)?;                    // error → motor off
    Ok(())                            // normal end → motor off
}
```

- Values are dropped in **reverse** order of declaration (like unwinding a stack).
- `drop(guard)` (`std::mem::drop`) ends it early. Calling `guard.drop()` yourself is error E0040.
- ⚠ `let _ = MotorGuard::start(..)` drops **immediately**: `_` doesn't bind. Use `let _motor = …`.

```eng
This is **fail-safe design** in the type system: the safe state (motor off, valve closed, heater off) is restored on every exit path. A `MutexGuard` and an SPI chip-select guard work the same way.
```

```book
[15.3 Drop](https://doc.rust-lang.org/book/ch15-03-drop.html)
```

---

# `Rc<T>`: shared ownership

Sometimes one value has **several owners**, and none of them clearly outlives the others. Several ADC channels share one calibration table:

```visual
{
  "type": "bindings",
  "title": "Reference counting",
  "code": "let table = Rc::new(CalTable::load());\nlet ch0 = Channel::new(&table, 0);\nlet ch1 = Channel::new(&table, 1);\ndrop(ch0);\ndrop(table);",
  "steps": [
    { "line": 0, "slots": [{ "name": "table", "type": "Rc<CalTable>", "value": "→ heap {count: 1, offsets}" }], "note": "Rc::new puts the table and a reference count on the heap." },
    { "line": 1, "slots": [{ "name": "table", "type": "Rc<CalTable>", "value": "→ heap {count: 2}" }, { "name": "ch0", "type": "Channel", "value": "Rc → same table" }], "note": "Rc::clone(&table) copies the POINTER and increments the count. The table is not copied." },
    { "line": 2, "slots": [{ "name": "table", "type": "Rc<CalTable>", "value": "→ heap {count: 3}" }, { "name": "ch0", "type": "Channel", "value": "Rc → same table" }, { "name": "ch1", "type": "Channel", "value": "Rc → same table" }], "note": "Three owners. Rc::strong_count(&table) == 3." },
    { "line": 3, "slots": [{ "name": "table", "type": "Rc<CalTable>", "value": "→ heap {count: 2}" }, { "name": "ch0", "type": "Channel", "value": "dropped" }, { "name": "ch1", "type": "Channel", "value": "Rc → same table" }], "note": "Dropping an owner decrements the count." },
    { "line": 4, "slots": [{ "name": "table", "type": "Rc<CalTable>", "value": "dropped" }, { "name": "ch0", "type": "Channel", "value": "dropped" }, { "name": "ch1", "type": "Channel", "value": "Rc → table {count: 1}" }], "note": "The original handle is gone, but ch1 still owns the table. It's freed when the count reaches 0." }
  ]
}
```

- `Rc<T>` gives **shared, read-only** access. Mutation needs `RefCell` (next lesson).
- Single-threaded only. Across threads you use `Arc<T>` (chapter 16).

```book
[15.4 Rc<T>](https://doc.rust-lang.org/book/ch15-04-rc.html)
```

---

# When is the heap fine on a microcontroller?

`Box`, `Rc` and `Vec` need a global allocator. `no_std` firmware has none until you add one, for example `esp-alloc`:

```rust
esp_alloc::heap_allocator!(size: 72 * 1024);   // 72 KB of the C3's 400 KB SRAM as heap
```

| situation | heap? |
|---|---|
| Host tools, simulators, tests on your PC | ✅ always fine |
| Allocate **once at startup** (buffers, config, Wi-Fi stack) | ✅ common, deterministic |
| Steady-state main loop, soft real time | ⚠ possible, watch fragmentation |
| Interrupt handler, hard real-time control loop | ❌ unbounded time, may fail |
| Safety-critical (IEC 62304 class C, …) | ❌ usually forbidden after init |

Without a heap: `static` buffers, `heapless::Vec<T, N>` (capacity in the type), `static_cell::StaticCell` for `'static` init-once values.

```why
`malloc` is not O(1), and it can fail when memory is fragmented, hours after boot. That's why real-time code allocates **up front**. Rust doesn't forbid the heap; it makes it visible, because without `alloc` the types simply don't exist.
```

---

# Preview: `Box<dyn Trait>`

A `Box` can also hold "some type that implements a trait", which is useful for a plug-in sensor bus:

```rust
trait Sensor { fn read(&mut self) -> f32; }

let mut bus: Vec<Box<dyn Sensor>> = vec![
    Box::new(Thermistor::new(0)),
    Box::new(Bmp280::new(0x76)),
];
for s in bus.iter_mut() { log(s.read()); }    // dynamic dispatch through a vtable
```

Each element has a different concrete type, but `Box<dyn Sensor>` has one size (a pointer plus a vtable pointer). Chapter 18 covers trait objects properly.

---

# Recap

- `Box<T>`: single owner, value on the heap. Needed for recursive types like an expression tree.
- `Deref` / `DerefMut`: your type acts like a reference; `&MyBuf` coerces to `&[f32]`.
- `Drop`: cleanup on every exit path, in reverse order. **`let _ =` drops immediately**; name the guard.
- `Rc<T>`: several owners, read-only, counted. `Rc::clone` is cheap; `Rc::strong_count` shows the owners.
- Firmware: heap at startup is fine, heap in an ISR is not.

**Task:** evaluate and simplify a boxed expression tree, give a sample buffer `Deref`, write a `MotorGuard` that logs "off" when dropped, and share a calibration table with `Rc`.
