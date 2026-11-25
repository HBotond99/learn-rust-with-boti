# `unsafe`: five extra abilities, nothing more

Safe Rust proves memory safety at compile time. Some correct programs can't be proven that way: talking to hardware, calling C, building a `Vec`. An `unsafe` block unlocks exactly **five superpowers**:

1. Dereference a **raw pointer** (`*const T`, `*mut T`)
2. Call an **`unsafe fn`** (including foreign C functions)
3. Read or write a **mutable `static`**
4. Implement an **`unsafe trait`** (like `Send` / `Sync`)
5. Access the fields of a **`union`**

Everything else stays checked: the borrow checker, types and bounds checks still run inside `unsafe`.

```why
`unsafe` doesn't mean "dangerous code here". It means **"the compiler can't check this, so I promise these conditions hold"**. The promise is written in a `// SAFETY:` comment, and a reviewer can find every one of them with a text search. In C, the whole program is one big unsafe block.
```

```book
[20.1 Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)
```

---

# Raw pointers

```rust
let mut adc_sample: u16 = 2048;
let p = &raw mut adc_sample;      // *mut u16 — creating one is safe
let r = 0x6000_4004 as *const u32; // any address, also safe to create

unsafe {
    *p += 1;                       // dereferencing needs unsafe
}
```

Raw pointers are C pointers: they **may be null, dangling or unaligned**, they ignore the borrow rules (many `*mut` to the same place are allowed), and they have no automatic cleanup.

Creating one is harmless. Only the **dereference** is unsafe, because that's where a bad address turns into undefined behaviour.

---

# `unsafe fn` and safe abstractions

An `unsafe fn` has preconditions the compiler can't check. Its docs list them under `# Safety`:

```rust
/// # Safety
/// `ptr` must be valid, 4-byte aligned, and stay valid while `Reg` is used.
pub unsafe fn new(ptr: *mut u32) -> Reg { Reg { ptr } }

impl Reg {
    pub fn read(&self) -> u32 {
        // SAFETY: `new`'s contract guarantees `ptr` is valid and aligned.
        unsafe { core::ptr::read_volatile(self.ptr) }
    }
}
```

The pattern: **one unsafe promise at construction, safe methods afterwards.** `Vec`, `split_at_mut` and every HAL crate are built this way. In edition 2024, an operation inside an `unsafe fn` still needs its own `unsafe { }` block, so each promise is visible.

```eng
Like a pressure vessel: the welding (unsafe code) is inspected once and certified, and then everyone can use the tank through its valves (the safe API) without re-inspecting the welds.
```

---

# Memory-mapped registers and `volatile`

On a microcontroller, peripherals appear as memory. The ESP32-C3 GPIO block starts at **`0x6000_4000`**:

| register | address | effect of writing `1 << n` |
|---|---|---|
| `GPIO_OUT_REG` | `0x6000_4004` | sets the whole output word |
| `GPIO_OUT_W1TS_REG` | `0x6000_4008` | pin n **high**, others untouched |
| `GPIO_OUT_W1TC_REG` | `0x6000_400C` | pin n **low**, others untouched |
| `GPIO_ENABLE_REG` | `0x6000_4020` | output-enable word |
| `GPIO_ENABLE_W1TS_REG` | `0x6000_4024` | enable pin n as output |
| `GPIO_IN_REG` | `0x6000_403C` | read the pin levels |

(Offsets from the ESP32-C3 Technical Reference Manual, GPIO chapter. Check the TRM for your chip revision.)

```rust
const GPIO_OUT_W1TS: *mut u32 = 0x6000_4008 as *mut u32;
unsafe { core::ptr::write_volatile(GPIO_OUT_W1TS, 1 << 8) }  // SuperMini LED pin
```

**Volatile** tells the optimizer: every read and write really happens, in order. A normal write to an address nobody reads again could be deleted; a normal read in a polling loop could be hoisted out of it.

---

# Why W1TS / W1TC exist

Setting one pin with plain `GPIO_OUT` is a **read-modify-write**:

```rust
let v = read_volatile(GPIO_OUT);       // 1. read
// ⚡ interrupt here changes another pin…
write_volatile(GPIO_OUT, v | 1 << 8);  // 2. …and this write undoes it
```

`W1TS` ("write 1 to set") and `W1TC` ("write 1 to clear") make it **one store**: the hardware updates only the pins whose bits are 1. No read, no race with interrupts, faster.

```visual
{ "type": "bits", "int": "u16", "value": 256, "title": "1 << 8: the word written to W1TS to set GPIO8" }
```

```eng
Bit-banding on ARM Cortex-M and the BSRR register on STM32 solve the same problem. Field updates (`modify`) still need read-modify-write, so in firmware they happen inside a critical section.
```

---

# FFI: calling C

```rust
unsafe extern "C" {
    safe fn abs(x: i32) -> i32;            // we promise it's always safe
    unsafe fn strlen(s: *const u8) -> usize;
}

#[unsafe(no_mangle)]                       // export a Rust fn to C
pub extern "C" fn pid_step(error: f32) -> f32 { 0.8 * error }
```

- Edition 2024 requires `unsafe extern` blocks: declaring a foreign signature is itself a promise.
- Items inside can be marked `safe fn`, so callers need no `unsafe`.
- `#[unsafe(no_mangle)]` keeps the symbol name, so C code (for example ESP-IDF components) can link against it.

```book
[Using extern functions to call external code](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html#using-extern-functions-to-call-external-code)
```

---

# `static mut`: avoid it

```rust
static mut TICKS: u32 = 0;

fn on_timer_irq() {
    unsafe { TICKS += 1; }                 // allowed, but a data race with main
}

let r = unsafe { &TICKS };                 // ❌ edition 2024: error, static_mut_refs
let p = &raw const TICKS;                  // ✅ raw pointer, no reference
```

A `static mut` is shared, mutable, global state: any interrupt can change it while `main` holds a reference. Edition 2024 makes **references** to a `static mut` a deny-by-default error.

Better choices:

- `static TICKS: AtomicU32` with `fetch_add`: lock-free, safe, works on the ESP32-C3.
- `critical_section::Mutex<RefCell<T>>` for bigger shared state.
- Pass ownership: the HAL gives you the peripheral once (`Peripherals::take()`).

---

# Recap

- `unsafe` unlocks five things: deref raw pointers, call unsafe fns, `static mut`, unsafe traits, unions. Nothing else is turned off.
- Wrap unsafe code in a **safe abstraction**: an `unsafe fn new` with a `# Safety` contract, then safe methods with `// SAFETY:` comments.
- Registers are memory at fixed addresses. Use `read_volatile` / `write_volatile`.
- Prefer W1TS / W1TC over read-modify-write for pins.
- FFI uses `unsafe extern "C"` and `#[unsafe(no_mangle)]`. Prefer atomics over `static mut`.

**Task:** build a safe `Reg` type over raw pointers, bit-field helpers, and a `GpioOut` driver that uses W1TS/W1TC on a simulated ESP32-C3 GPIO block.
