# Interior mutability

The borrow rules say: many `&T` **or** one `&mut T`. Sometimes a value must change behind a shared `&`:

```rust
pub trait AlarmSink {
    fn raise(&self, msg: &str);          // &self: the HAL decided this, not you
}

struct MockAlarm { raised: Vec<String> }
impl AlarmSink for MockAlarm {
    fn raise(&self, msg: &str) {
        self.raised.push(msg.into());    // ❌ error[E0596]: cannot borrow `self.raised`
    }                                    //    as mutable, as it is behind a `&` reference
}
```

**Interior mutability** types move the check from compile time to **run time**, or make it unnecessary:

| type | gives you | check |
|---|---|---|
| `Cell<T>` | `get()` / `set()` copies of a `Copy` value | none needed: no references handed out |
| `RefCell<T>` | `borrow()` → `Ref<T>`, `borrow_mut()` → `RefMut<T>` | counted at run time, **panics** on conflict |

```book
[15.5 RefCell and interior mutability](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)
```

---

# `RefCell`: borrow rules at run time

```rust
use std::cell::RefCell;

struct MockAlarm { raised: RefCell<Vec<String>> }
impl AlarmSink for MockAlarm {
    fn raise(&self, msg: &str) {
        self.raised.borrow_mut().push(msg.into());   // ✅ RefMut lives until the `;`
    }
}
```

The rules are the same as at compile time, but they're **counted** while the program runs:

```rust
let log = RefCell::new(vec![1, 2]);
let a = log.borrow();            // readers: 1
let b = log.borrow();            // readers: 2 ✅
let w = log.borrow_mut();        // 💥 panic: already borrowed: BorrowMutError

if let Ok(mut w) = log.try_borrow_mut() { w.push(3) }   // no panic: Err while borrowed
```

```why
Some sharing patterns are correct but impossible to prove at compile time: a mock in a test, a graph, a value touched by both the main loop and a callback. `RefCell` keeps the **same safety guarantee** (no aliasing `&mut`), and the price is a counter and a possible panic, never undefined behaviour.
```

---

# `Rc<RefCell<T>>`: shared *and* mutable

`Rc` gives several owners, `RefCell` gives mutation. Together they model state shared between the main loop and a callback:

```rust
let adc = Rc::new(RefCell::new(AdcState::default()));

let isr_state = Rc::clone(&adc);
let mut on_conversion = move |raw: u16| {        // the "interrupt handler"
    let mut s = isr_state.borrow_mut();
    if s.pending.is_some() { s.overruns += 1; }  // main loop was too slow
    s.pending = Some(raw);
};

on_conversion(2048);                             // the hardware fires…
let sample = adc.borrow_mut().pending.take();    // …the main loop collects
```

`Option::take()` moves the value out and leaves `None`: one producer, one consumer, and the overrun counter tells you when samples were lost.

---

# Detecting the double borrow

What if the "interrupt" fires **while the main loop holds a borrow**?

```rust
let guard = adc.borrow();          // main loop is reading the state…
on_conversion(2051);               // …ISR calls borrow_mut() → 💥 panic
```

On real hardware that's the classic race: the ISR modifies a struct the main loop is halfway through reading. `RefCell` turns it into a loud panic instead of corrupted data. An ISR mustn't panic, though, so a robust handler uses `try_borrow_mut` and **counts** the miss:

```rust
match isr_state.try_borrow_mut() {
    Ok(mut s) => { s.pending = Some(raw); }
    Err(_) => missed.set(missed.get() + 1),      // missed: Rc<Cell<u32>>
}
```

```eng
This mirrors a **lock-free ISR rule**: never block or wait in an interrupt. Either the data is free *now*, or you record the event and leave. On the MCU, a critical section (next slides) makes the conflict impossible instead.
```

---

# Reference cycles and `Weak<T>`

Two `Rc`s that point at each other never reach a count of 0, so the memory **leaks**. Break the cycle: parents **own** children (`Rc`), and children only **refer** to their parent (`Weak`).

```rust
pub struct Node {
    pub name: String,
    parent: RefCell<Weak<Node>>,          // doesn't keep the parent alive
    children: RefCell<Vec<Rc<Node>>>,     // owns the children
}

let bus = Node::new("i2c0");
let imu = Node::new("imu");
*imu.parent.borrow_mut() = Rc::downgrade(&bus);   // Weak: weak_count + 1
bus.children.borrow_mut().push(Rc::clone(&imu));  // Rc:   strong_count + 1

imu.parent.borrow().upgrade()   // Some(Rc<Node>) while bus lives, None after
```

| | `Rc<T>` | `Weak<T>` |
|---|---|---|
| keeps value alive | yes (`strong_count`) | no (`weak_count`) |
| access | `&*rc` directly | `upgrade()` → `Option<Rc<T>>` |

```book
[15.6 Reference cycles](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html)
```

---

# On the MCU: `Mutex<RefCell<Option<T>>>`

An interrupt handler is a function with **no parameters**, so shared state must be a `static`. `Rc` and `RefCell` are not `Sync`, so they can't be statics. The embedded pattern:

```rust
use core::cell::{Cell, RefCell};
use critical_section::Mutex;

// Option: the peripheral is created in main(), after the static is initialised
static BUTTON: Mutex<RefCell<Option<Input<'static>>>> = Mutex::new(RefCell::new(None));
static PRESSES: Mutex<Cell<u32>> = Mutex::new(Cell::new(0));

#[handler]
fn gpio_isr() {
    critical_section::with(|cs| {                       // interrupts masked in here
        if let Some(btn) = BUTTON.borrow_ref_mut(cs).as_mut() {
            btn.clear_interrupt();
            let n = PRESSES.borrow(cs);
            n.set(n.get() + 1);
        }
    });
}
```

- `critical_section::Mutex` only hands out the inner value **inside** `critical_section::with`. The `cs` token proves interrupts are masked.
- On the single-core ESP32-C3, a critical section disables interrupts, so the ISR **can't** fire during a main-loop borrow.

---

# On the MCU: the main side

```rust
#[esp_hal::main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default());
    let mut io = Io::new(p.IO_MUX);
    io.set_interrupt_handler(gpio_isr);

    let mut btn = Input::new(p.GPIO9, InputConfig::default().with_pull(Pull::Up)); // BOOT button
    btn.listen(Event::FallingEdge);
    critical_section::with(|cs| BUTTON.borrow_ref_mut(cs).replace(btn));   // hand it over

    loop {
        let n = critical_section::with(|cs| PRESSES.borrow(cs).get());     // keep it short!
        /* … */
    }
}
```

*(esp-hal 1.x names; details change between versions.)*

| std model in the task | firmware |
|---|---|
| `Rc<RefCell<AdcState>>` | `static Mutex<RefCell<Option<Adc>>>` |
| the ISR closure | `#[handler] fn adc_isr()` |
| `try_borrow_mut` → count a miss | critical section → no conflict possible |

For a single counter or flag, atomics are lighter. The C3 (rv32imc) has no atomic read-modify-write instructions, so use `portable-atomic` with its `critical-section` feature.

---

# Recap

- `Cell<T>`: `get`/`set` for `Copy` values. `RefCell<T>`: `borrow`/`borrow_mut`, checked **at run time**.
- A conflicting borrow panics (`BorrowMutError`); `try_borrow` / `try_borrow_mut` return `Err` instead.
- `Rc<RefCell<T>>` = shared ownership + mutation (single thread).
- Cycles of `Rc` leak; point "upwards" with `Weak` and `upgrade()` when you need it.
- Firmware: `static X: Mutex<RefCell<Option<T>>>` + `critical_section::with(|cs| …)` shares a peripheral with an ISR.

**Task:** a mock alarm sink with `RefCell`, an ADC shared between a main loop and an "ISR" closure that detects the double borrow, and a sensor tree with `Weak` parent links.
