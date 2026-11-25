# Who owns the DMA buffer?

A DMA controller writes ADC samples into a buffer while the CPU runs other code. Somebody has to decide **who may touch that buffer, and when it is freed**. C leaves this to comments and discipline. Rust puts it in the type system.

The three ownership rules:

1. Each value has exactly **one owner** (a variable, a struct field, a function parameter).
2. There can only be one owner **at a time**.
3. When the owner goes out of scope, the value is **dropped** (freed, closed, reset).

No garbage collector, no manual `free()`. The compiler checks the rules at compile time and they cost nothing at run time.

```why
Use-after-free, double-free and memory leaks cause many of the worst firmware bugs, and in a medical device they are safety issues. Ownership makes the first two **compile errors**, and leaks rare.
```

```book
[4.1 What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
```

---

# Stack and heap

- **Stack**: fixed-size values with a known lifetime: `u16`, `f32`, `bool`, `[u8; 64]`. Pushing and popping is just moving the stack pointer.
- **Heap**: data whose size is known only at run time: a `String` from a serial line, a `Vec` of samples. Allocating means asking the allocator for space.

A `String` or `Vec` is split in two: a small **header on the stack** (pointer, length, capacity), and the data on the heap.

```rust
let label = String::from("ECG");      // stack: ptr/len=3/cap=3 → heap: "ECG"
let mut samples: Vec<u16> = Vec::new();
samples.push(2048);                   // heap grows; header updates
```

```eng
On the ESP32-C3 the stack and heap share the 400 KB of SRAM. Bare-metal firmware often has **no heap at all** (no `String`, no `Vec`) and uses fixed-size `heapless` buffers instead. Ownership rules apply exactly the same to those: a `[u16; 256]` buffer has an owner too.
```

---

# Move: assignment transfers ownership

```visual
{
  "type": "bindings",
  "title": "Moving a heap buffer",
  "code": "let a = String::from(\"ECG lead II\");\nlet b = a;\nprintln!(\"{a}\");\nprintln!(\"{b}\");",
  "steps": [
    { "line": 0, "slots": [{ "name": "a", "type": "String", "value": "→ heap \"ECG lead II\"" }], "note": "`a` owns the heap text. The stack slot holds pointer, length and capacity." },
    { "line": 1, "slots": [{ "name": "a", "type": "String", "value": "moved", "error": true }, { "name": "b", "type": "String", "value": "→ heap \"ECG lead II\"" }], "note": "`let b = a` copies the header (pointer, length, capacity), not the text. Now two headers point at the same heap block, so Rust treats `a` as invalid: ownership MOVED to `b`." },
    { "line": 2, "slots": [{ "name": "a", "type": "String", "value": "moved", "error": true }, { "name": "b", "type": "String", "value": "→ heap \"ECG lead II\"" }], "note": "❌ error[E0382]: borrow of moved value: `a`. Without this rule, both `a` and `b` would free the same block at the end of the scope: a double free." },
    { "line": 3, "slots": [{ "name": "a", "type": "String", "value": "moved", "error": true }, { "name": "b", "type": "String", "value": "→ heap \"ECG lead II\"" }], "note": "Delete line 3 and it compiles. At the closing `}` only `b` is dropped, so the text is freed exactly once." }
  ]
}
```

A move is a cheap shallow copy **plus** the rule that the source is now dead. Nothing is duplicated on the heap.

---

# Copy types and `clone()`

```visual
{
  "type": "bindings",
  "title": "Copy vs. clone",
  "code": "let raw: u16 = 2048;\nlet r2 = raw;\nlet cfg = String::from(\"kp=1.2\");\nlet backup = cfg.clone();",
  "steps": [
    { "line": 0, "slots": [{ "name": "raw", "type": "u16", "value": "2048" }], "note": "A u16 lives entirely on the stack. There's nothing on the heap to protect." },
    { "line": 1, "slots": [{ "name": "raw", "type": "u16", "value": "2048" }, { "name": "r2", "type": "u16", "value": "2048" }], "note": "u16 is `Copy`: assignment duplicates the bits, and both stay usable. No move." },
    { "line": 2, "slots": [{ "name": "raw", "type": "u16", "value": "2048" }, { "name": "r2", "type": "u16", "value": "2048" }, { "name": "cfg", "type": "String", "value": "→ heap \"kp=1.2\"" }], "note": "A String owns heap data, so it is NOT Copy." },
    { "line": 3, "slots": [{ "name": "raw", "type": "u16", "value": "2048" }, { "name": "r2", "type": "u16", "value": "2048" }, { "name": "cfg", "type": "String", "value": "→ heap \"kp=1.2\" (block A)" }, { "name": "backup", "type": "String", "value": "→ heap \"kp=1.2\" (block B)" }], "note": "`.clone()` is an explicit deep copy: a second heap block. Two owners, two blocks, both valid." }
  ]
}
```

**Copy types:** all integers, `f32`/`f64`, `bool`, `char`, and tuples/arrays made only of Copy types (`[u8; 4]`, `(i16, i16)`).

**`clone()` is visible on purpose.** When you see it, you know memory is being copied. On a 400 KB chip that matters.

---

# Functions take ownership, and can give it back

Passing a value to a function works exactly like assignment: a `String`/`Vec` **moves in**, a `u16` is copied.

```rust
fn log_and_drop(frame: Vec<u8>) {      // frame is moved in
    println!("{} bytes", frame.len());
}                                      // frame dropped here: heap freed

fn add_crc(mut frame: Vec<u8>) -> Vec<u8> {
    let mut crc = 0u8;
    for b in &frame { crc ^= *b; }     // XOR checksum
    frame.push(crc);
    frame                              // ownership moved back out
}

let f = vec![0xAA, 0x03, 0x10];
let f = add_crc(f);     // move in, move back out
log_and_drop(f);        // gone for good
// println!("{:?}", f); // ❌ E0382: value used after move
```

`mut frame` in the parameter list: the function owns the value now, so it may decide to change it.

Returning ownership every time is clumsy. The next lesson fixes that with **borrowing**. For now, "move in, move out" is what the task uses.

---

# Drop: deterministic cleanup (RAII)

When the owner goes out of scope, Rust calls `drop` on the value, **always, at a known point**: the closing `}`.

```rust
{
    let samples = vec![0u16; 1024];   // 2 KB allocated
    process(&samples);
}                                     // ← freed exactly here
```

A type can run its own code when dropped (`impl Drop`, chapter 15). Drivers use this for cleanup that must not be forgotten:

- a GPIO pin returns to a safe state (input, no drive),
- a mutex guard unlocks,
- a file or socket closes,
- a DMA transfer is stopped before its buffer is freed.

You can drop early with `drop(value)`. That's just a function that takes ownership and does nothing.

```eng
RAII = *Resource Acquisition Is Initialization*. It's the software version of a **fail-safe default**: a dead-man's switch that de-energizes the heater when the operator lets go, no matter which path the program took.
```

---

# Peripherals are unique values

A microcontroller has exactly one GPIO8. Embedded Rust models every peripheral as a value with **one owner**: you can't have two drivers fighting over the same pin.

```rust
// esp-hal 1.x on the ESP32-C3 SuperMini (blue LED on GPIO8)
let p = esp_hal::init(esp_hal::Config::default());   // all peripherals, once

let led = Output::new(p.GPIO8, Level::High, OutputConfig::default());
//                    ^^^^^^^ GPIO8 is MOVED into the driver

let pwm = Output::new(p.GPIO8, Level::Low, OutputConfig::default());
// ❌ error[E0382]: use of moved value: `p.GPIO8`
```

- The `Peripherals` struct is handed out **once** (PACs: `Peripherals::take()` returns `Some` the first time, then `None`).
- Each field (`GPIO8`, `SPI2`, `ADC1`, …) is a value that moves into the driver that uses it.
- Dropping the driver ends the ownership. Some HALs give the pin back with a `free()`/`release()` method.

```why
"Two pieces of code configured the same pin" is a classic bring-up bug that takes a scope and an afternoon to find. Here it's a compile error with a line number.
```

---

# Recap

- One owner at a time; the value is dropped when its owner goes out of scope.
- `let b = a;` and passing to a function **move** heap-owning values (`String`, `Vec`). The source can't be used afterwards (E0382).
- Copy types (integers, floats, `bool`, `char`, arrays/tuples of them) are duplicated instead.
- `.clone()` is an explicit, visible deep copy.
- A function can take ownership and hand it back in its return value.
- Drop runs at a known point: RAII cleanup for memory, pins, locks and DMA.
- Peripherals are unique values: a pin moved into one driver can't be used by another.

**Task:** pass sample buffers and serial frames through functions that take and return ownership, split an ECG recording into two owned leads, and blink and release a simulated GPIO pin.
