# Welcome to Learn Rust with Boti 🦀

This course follows **The Rust Programming Language** ("the book") chapter by chapter, but every example is from an engineer's world: **embedded firmware, control systems, computational imaging and biomedical signals**.

How each concept works:

1. **Slides** explain the idea, with diagrams you can click and drag.
2. A **programming task** runs in the editor here. Your code is compiled by the real Rust compiler and checked by hidden tests. Many tasks plot or draw their result.
3. When the tests pass, the concept's syntax drops into your **cheat sheet** (right panel).
4. Write a **note** in your own words for any concept. Notes show up in the cheat sheet next to the syntax.

The bar at the top shows how far into the book you are.

```book
Chapter 1 of the book: [Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html)
```

---

# Why Rust for embedded?

Most firmware is still written in C. C is fast and close to the hardware, but the compiler lets whole classes of bugs through, and many of them end up in the field:

| Bug class | C | Rust |
|---|---|---|
| Buffer overflow / out-of-bounds write | silent memory corruption | compile error, or a defined panic |
| Use-after-free, dangling pointer | undefined behaviour | rejected by the **borrow checker** |
| Data race between ISR and main loop | undefined behaviour | rejected unless you synchronise |
| Forgot to handle an error code | compiles fine | `Result` must be handled |
| Unhandled state in a state machine | `default:` hides it | `match` must be exhaustive |

All of this is checked **at compile time, with zero runtime cost**. There is no garbage collector and no hidden allocation, and the generated code is as fast as C.

```why
On a medical or safety-critical device, a bug that **cannot compile** is far cheaper than one found in verification, or by a patient. Rust moves a large share of the safety analysis into the compiler.
```

---

# The toolchain

| Tool | What it does |
|---|---|
| `rustup` | installs and updates compilers and **targets** (e.g. `riscv32imc-unknown-none-elf` for your ESP32-C3) |
| `rustc` | the compiler (this app calls it for you) |
| `cargo` | build system + package manager + test runner |

```rust
// cargo new blinky      -> creates a project
// cargo build           -> compile (debug)
// cargo build --release -> optimised build for flashing
// cargo check           -> type-check only, very fast
// cargo test            -> run tests  (what the "Run tests" button does)
fn main() {
    println!("Hello, engineer!");
}
```

Every task in this app is a small cargo library. You edit `src/lib.rs`, and the app runs `cargo test` against hidden tests.

---

# std vs. no_std: the bare-metal mindset

On your PC, programs use **`std`**: files, threads, heap memory, `println!`. A microcontroller has no operating system, so firmware uses only **`core`**, the part of the standard library that needs nothing from an OS.

| Layer | Example crate | Role |
|---|---|---|
| your application | `my-firmware` | control logic, signal processing |
| HAL (hardware abstraction layer) | `esp-hal` | safe GPIO, ADC, PWM, I²C drivers |
| PAC (peripheral access crate) | `esp32c3` | raw register definitions, generated from the chip's SVD file |
| silicon | ESP32-C3 | RISC-V core, 160 MHz, 400 KB SRAM |

A preview of what you will flash to your **ESP32-C3 SuperMini** in Chapter 22 (its onboard LED sits on GPIO8):

```rust
#![no_std]   // no operating system, only `core`
#![no_main]  // no normal main(); the HAL provides the entry point

use esp_hal::{delay::Delay, gpio::{Level, Output, OutputConfig}, main};
use esp_backtrace as _; // what to do on panic: print a backtrace and halt

#[main]
fn main() -> ! {          // `!` = this function never returns
    let p = esp_hal::init(esp_hal::Config::default());
    let mut led = Output::new(p.GPIO8, Level::High, OutputConfig::default());
    let delay = Delay::new();
    loop {
        led.toggle();
        delay.delay_millis(500);
    }
}
```

Don't worry about understanding all of it yet. By Chapter 22 every line will make sense.

---

# Most of what you learn runs everywhere

Most firmware logic (filters, controllers, state machines, image processing) doesn't touch hardware at all. In Rust you write that logic once, **test it on your PC**, and run the same code on the chip.

```eng
That's why almost every task in this course runs on your PC: a PID controller, an FIR filter or a beat detector is pure maths. In Chapters 10–11 you'll see how traits let a sensor driver work with real hardware *and* with a fake "mock" bus in tests.
```

```why
Testing control and signal-processing code on the host is the biggest productivity gain in embedded Rust. Flashing and debugging on a board is slow; `cargo test` takes seconds.
```

---

# How the tasks work

- The **left side** describes the task. **Hints** are folded away, so you only open them if you need them.
- The **editor** is your `src/lib.rs`. Look for the `TODO`s.
- **Ctrl + Enter** compiles and runs the tests.
- **Compiler errors** appear as red squiggles and in the results panel. Click an error to jump to its line. Rust's error messages are famously helpful, so read them!
- Your code is saved automatically, so you can leave and come back.

Ready? Mark this lesson complete and start Chapter 3 (Chapter 2 is being written).
