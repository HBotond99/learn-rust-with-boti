# From your PC to the chip: what changes

Firmware is still Rust, but four things on a PC program are missing on a bare microcontroller:

| On the PC | On the ESP32-C3 | What you write instead |
|---|---|---|
| `std` (files, threads, heap, `println!`) | only `core` | `#![no_std]` |
| an OS calls `main()` | nothing calls anything; the CPU jumps to a reset vector | `#![no_main]` + an **entry macro** (`#[esp_hal::main]`) |
| a panic unwinds and prints | nowhere to unwind to | a **`#[panic_handler]`** you must supply |
| the program exits | firmware never exits | `fn main() -> !` with a `loop` |

```rust
#![no_std]   // link against `core` only
#![no_main]  // no C-style main; the HAL's runtime provides the reset handler

#[esp_hal::main]          // marks the function the runtime jumps to after init
fn main() -> ! {          // `!` = never returns
    loop {}
}
```

```why
`no_std` is not a limitation you fight. It's a **guarantee**: nothing in your binary can secretly allocate, spawn a thread or block on a file. You get exactly the code you wrote plus the HAL.
```

```book
The book does not cover embedded. These are the matching references: [The Embedded Rust Book](https://docs.rust-embedded.org/book/) · [The Rust on ESP Book](https://docs.espressif.com/projects/rust/book/)
```

---

# The panic handler

With `no_std`, the compiler refuses to link until **exactly one** function decides what a panic does:

```rust
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}            // simplest possible policy: freeze
}
```

You almost never write this by hand. Pick a crate that provides it:

| crate | behaviour | use when |
|---|---|---|
| `esp-backtrace` (features `esp32c3`, `panic-handler`, `println`) | prints the panic message and a backtrace over USB serial, then halts | development: you **see** which `unwrap()` failed |
| `panic-halt` | spins forever, prints nothing | smallest binary |
| `panic-reset` | resets the chip | a field device that should recover by itself |

```rust
use esp_backtrace as _;   // `as _` = link the crate for its side effect (the handler)
```

```eng
This is your **fail-safe state**. On a medical or motor-control device, "halt" may be the wrong policy: a reset (or first driving every actuator to a safe level) is often what the risk analysis asks for. In Rust that policy lives in one auditable function.
```

---

# Your board: ESP32-C3 SuperMini

| What | Pin / value | Notes |
|---|---|---|
| CPU | RISC-V `rv32imc`, 160 MHz, 400 KB SRAM, 4 MB flash | target `riscv32imc-unknown-none-elf`. No FPU, so `f32` is emulated in software |
| Onboard LED (blue) | **GPIO8** | on most SuperMini boards it is **active-LOW**: LED from 3V3 through a resistor into GPIO8. Drive the pin **low** to light it. Check yours: clones differ |
| BOOT button | **GPIO9** | pulls GPIO9 to GND when pressed. Usable as an input after boot |
| RST button | EN (chip enable) | hardware reset |
| USB-C | GPIO18 (D−) / GPIO19 (D+) | goes to the chip's built-in **USB-Serial-JTAG**: flashing, serial console and JTAG debugging, no adapter needed |
| ADC inputs | GPIO0–GPIO4 (ADC1) | next lesson |
| Strapping pins | GPIO2, GPIO8, GPIO9 | sampled at reset. Don't hold them at the wrong level during power-up |

```why
GPIO9 low at reset puts the chip into **download mode**. That's why the BOOT button exists, and also why you must not wire a sensor that pulls GPIO9 low at power-up. Likewise GPIO8 must not be held low at reset, which is fine with the LED wiring above.
```

Don't use GPIO18/19 for anything else, or you lose the USB connection you flash through.

---

# Blinky with esp-hal 1.x

```rust
#![no_std]
#![no_main]

use esp_backtrace as _;                     // panic handler
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};

// esp-hal 1.x boots through Espressif's 2nd-stage bootloader, which wants an
// app descriptor in the image. esp-generate adds this line for you.
esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    // Clocks, watchdogs, and *ownership* of every peripheral, exactly once.
    let peripherals = esp_hal::init(esp_hal::Config::default());

    // Level::High = LED OFF at start on an active-low board.
    let mut led = Output::new(peripherals.GPIO8, Level::High, OutputConfig::default());
    let delay = Delay::new();

    loop {
        led.set_low();              // on  (active-low)
        delay.delay_millis(100);
        led.set_high();             // off
        delay.delay_millis(900);
    }
}
```

`peripherals.GPIO8` is a **value you own**. Pass it to `Output::new` and it's moved, so no other code can also drive GPIO8. Ownership from Chapter 4 is enforcing your pin map at compile time.

**Version note.** esp-hal's API changed a lot before 1.0 (Oct 2025), and many online examples are older (`Io::new`, `Delay::new(&clocks)`, `Gpio8::into_push_pull_output()`). This slide follows esp-hal **1.0**. Always compare with what `esp-generate` puts in *your* project and check `esp-hal` in its `Cargo.toml`. If the names differ, the template is right and this slide is out of date.

---

# The project skeleton

`esp-generate` creates the project. It replaces the older `cargo generate esp-rs/esp-template`, which is no longer maintained (as of late 2025, check the esp-rs GitHub if in doubt).

```rust
// .cargo/config.toml (generated)
// [target.riscv32imc-unknown-none-elf]
// runner = "espflash flash --monitor --chip esp32c3"   // what `cargo run` does
// rustflags = ["-C", "link-arg=-Tlinkall.x"]          // esp-hal's linker script
//
// [build]
// target = "riscv32imc-unknown-none-elf"              // default target: plain `cargo build` cross-compiles

// Cargo.toml (excerpt)
// [profile.dev]
// opt-level = "s"          // unoptimised code is too slow for some drivers
//
// [profile.release]
// opt-level = "s"          // size-optimised
// lto = "fat"
// codegen-units = 1        // better optimisation, slower build
// debug = 2                // debug info stays in the ELF on your PC, NOT in flash
```

- **Linker script.** On Cortex-M you write a `memory.x` with FLASH/RAM origins and lengths. With esp-hal you don't: the HAL ships `linkall.x`, which knows the C3's memory map (flash mapped via cache at `0x4200_0000`, SRAM at `0x3FC8_0000`). The `-Tlinkall.x` flag pulls it in.
- **Runner.** `cargo run` builds the ELF, then hands its path to the runner. That's why `cargo run --release` flashes the board.
- Some template versions also add `[unstable] build-std = ["core", "alloc"]`. That's fine; leave it as generated.

---

# Flash your board, step by step

```rust
// 1. Target (already installed on this PC):
//      rustup target add riscv32imc-unknown-none-elf
// 2. Tools (once, takes a few minutes):
//      cargo install esp-generate espflash
//      cargo install probe-rs-tools --locked      // optional: debugger
// 3. Generate a project (interactive menu; pick esp-backtrace + defaults):
//      esp-generate --chip esp32c3 blinky
//      cd blinky
// 4. Replace src/bin/main.rs with the blinky from the previous slide
//    (keep the template's lines that differ, e.g. its esp_app_desc!()).
// 5. Plug in the SuperMini with a USB-C *data* cable.
//    Windows shows a COM port "USB JTAG/serial debug unit". No driver needed.
// 6. Build, flash and open the serial monitor:
//      cargo run --release
//    which is the same as
//      espflash flash --monitor target/riscv32imc-unknown-none-elf/release/blinky
// 7. Ctrl+C leaves the monitor. The firmware keeps running.
```

**If the port doesn't show up or flashing hangs:** hold **BOOT**, tap **RST**, release BOOT. The chip is now in ROM download mode, and flashing will work. Then press RST again to run your code.

**probe-rs instead of espflash:** `probe-rs run --chip esp32c3 target/riscv32imc-unknown-none-elf/release/blinky` uses the same USB port, but as a **JTAG** probe: breakpoints, stepping, and `defmt`/RTT logging. Set it as the runner in `.cargo/config.toml` if you like it better.

---

# Keep the logic off the hardware

The blinky above mixes **what** (the pattern) with **how** (GPIO8, active-low). Split them with a trait, exactly like `embedded-hal`'s `OutputPin`:

```rust
pub trait Pin {
    fn set_high(&mut self);
    fn set_low(&mut self);
    fn is_set_high(&self) -> bool;
}

/// Active-low LED: "high" (= on) at the logic level means a LOW pin.
pub struct ActiveLow<P: Pin> { inner: P }

impl<P: Pin> Pin for ActiveLow<P> {
    fn set_high(&mut self) { self.inner.set_low(); }
    // …
}
```

Your pattern code says `led.set_high()` and means "on". Whether that's a low or a high pin is decided **once**, at the type level: `ActiveLow<Output>` on the SuperMini, plain `Output` on a board with an active-high LED, and a `MockPin` in tests.

A heartbeat pattern (double blink, period 1 s) as a pure function of time:

```visual
{ "type": "plot", "title": "heartbeat_pattern(t): on 0–100 ms and 200–300 ms of every second", "xLabel": "t (20 ms steps)", "yLabel": "LED", "series": [ { "name": "LED on", "step": true, "data": [1,1,1,1,1,0,0,0,0,0,1,1,1,1,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,1,1,1,1,0,0,0,0,0,1,1,1,1,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0] } ] }
```

---

# Don't block: a blinker state machine

`delay.delay_millis(900)` burns 900 ms of CPU doing nothing. While it waits, it can't read a sensor or answer a button. The fix is a **state machine you advance with elapsed time**:

```rust
loop {
    let now = Instant::now();
    let dt = (now - last).as_millis() as u32;
    last = now;

    blinker.tick(dt);        // toggles the pin when its phase runs out
    pump.tick(dt);           // other jobs share the same loop
    alarm.tick(dt);
}
```

Inside `tick`, the important detail is **carrying the remainder over**. If 13 ms elapsed and the phase had 5 ms left, the next phase has already used 8 ms. Throw that away and every period gets a bit longer: the blinker **drifts**.

```eng
Same structure as a PLC scan cycle, or a sampled controller: state + `Δt` in, new state + outputs out. In the next lessons, Embassy's `Ticker` gives you drift-free timing without writing the bookkeeping yourself.
```

---

# Recap

- `#![no_std]` + `#![no_main]` + an entry macro (`#[esp_hal::main]`) + one `#[panic_handler]` (usually from `esp-backtrace`).
- `esp_hal::init` hands you every peripheral **once**; moving a pin into a driver makes the pin map a compile-time fact.
- SuperMini: LED on **GPIO8, usually active-low**; BOOT on GPIO9; USB-C = built-in USB-Serial-JTAG, so `cargo run --release` flashes it.
- `esp-generate` sets up the target, the `espflash` runner and `linkall.x`. Trust its versions over any slide.
- Separate pattern logic from pins with a trait; carry the leftover time so the blinker doesn't drift.

**Task:** build the hardware-independent half of a blinky: a mock pin, an `ActiveLow` wrapper, a heartbeat pattern and a non-blocking `Blinker` state machine. The tests plot the waveform your pin would see.
