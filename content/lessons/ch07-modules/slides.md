# Packages, crates, modules

| term | what it is | firmware example |
|---|---|---|
| **package** | a folder with `Cargo.toml`; builds one or more crates | your `blinky/` project |
| **crate** | one compilation unit: a binary (`src/main.rs`) or a library (`src/lib.rs`) | `esp-hal`, `embedded-hal`, your firmware |
| **module** | a named scope *inside* a crate: `mod gpio { … }` | `esp_hal::gpio`, `esp_hal::uart` |
| **path** | the name of an item in the module tree | `esp_hal::gpio::Output` |

A package can have at most **one** library crate and any number of binaries (`src/bin/*.rs`). The crate root (`main.rs` or `lib.rs`) is module `crate`; every `mod` declaration adds a child to that tree.

```why
Without modules, a 20 000-line firmware is one flat namespace: every helper can call every register, and changing one driver can break the application anywhere. Modules let you draw **boundaries** that the compiler enforces: the application can use the LED driver, but not poke the GPIO registers behind its back.
```

```book
[7 Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html) · [7.1 Packages and Crates](https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html) · [7.2 Modules](https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html)
```

---

# Layering firmware: PAC → HAL → driver → application

```text
crate (lib.rs)
├── pac            registers: struct Gpio { enable: u32, out: u32 }      (generated from the SVD file)
├── hal
│   └── gpio       Output::new(), set_high(), set_low()                  (safe, typed pins)
├── drivers
│   └── led        Led::new(pin, active_low), on(), off()                (a device on a pin)
└── app            App::init(), tick(t_ms)                               (what the product does)
```

Each layer only uses the one below it. The real embedded Rust stack looks exactly like this:

- **PAC** (`esp32c3` crate): one struct per peripheral, generated from the vendor's SVD register description.
- **HAL** (`esp-hal`): safe types like `Output<'_>`, implementing the `embedded-hal` traits.
- **Drivers**: crates like `ssd1306` or `bme280`, written against `embedded-hal` traits, so they run on any chip.
- **Application**: your `main.rs`.

---

# Private by default

Everything inside a module is **private to that module** (and its children) unless marked `pub`:

```rust
mod hal {
    pub mod gpio {
        pub struct Output { pin: u8 }      // type public, field private
        impl Output {
            pub fn new(pin: u8) -> Output { Output { pin } }
        }
        fn mask(pin: u8) -> u32 { 1 << pin }   // private helper
    }
}
```

- Children can see their parents' private items; parents can't see into children's private items.
- `pub struct` makes the type visible, **not** its fields. Each field needs its own `pub`.
- `pub enum` makes all its variants public.
- A private `pin` field means nobody outside `gpio` can write `Output { pin: 3 }`. The only way to get an `Output` is `new`, which also configures the hardware.

```eng
That's an **invariant enforced by visibility**: "every `Output` value is a pin that really is configured as output". The HAL can rely on it in every method, and the application can't break it, even by accident.
```

---

# Paths: absolute, relative, `super`

```rust
pub mod drivers {
    pub mod led {
        use crate::hal::gpio::Output;      // absolute: starts at the crate root
        pub struct Led { out: Output, active_low: bool }
    }
}

pub mod app {
    use super::drivers::led::Led;          // relative: super = the parent module
    pub fn init() { /* Led::new(…) */ }
}
```

- `crate::…` starts at the root of **this** crate. `other_crate::…` starts at a dependency.
- `self::…` = the current module, `super::…` = the parent (like `..` in a file path).
- Which one to use? Absolute paths survive moving the *caller*; `super` paths survive moving parent and child *together*. The book prefers absolute paths.

```book
[7.3 Paths](https://doc.rust-lang.org/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html)
```

---

# What the privacy errors look like

```text
error[E0603]: module `gpio` is private
  --> src/lib.rs:58:20
   |
58 |         use crate::hal::gpio::Output;
   |                         ^^^^ private module

error[E0624]: associated function `new` is private
   --> src/lib.rs:112:28
    |
112 |             let led = Led::new(pin, true);
    |                            ^^^ private associated function
```

The fix is to add `pub` exactly where the boundary should be opened, and **nowhere else**. Making everything `pub` makes the errors go away and throws away the layering.

Finer control when "public" is too much:

```rust
pub(crate) fn mask(pin: u8) -> u32 { … }   // visible anywhere in this crate, not to users
pub(super) fn calibrate() { … }            // visible to the parent module only
```

---

# `use`: shortcuts into scope, and re-exports

```rust
use crate::hal::gpio::Output;                 // bring one item into scope
use crate::pac::{self, Gpio};                 // nested: `pac` and `pac::Gpio`
use crate::drivers::led::Led as StatusLed;    // rename with `as`
use std::collections::*;                      // glob: mostly for preludes and tests
```

- `use` only creates a **shortcut** in the current module. It doesn't copy code or change visibility. A `use` at the top of the file isn't visible inside a child `mod`.
- Idiom: for functions, import the parent module (`gpio::set_high(…)`); for types, import the type itself (`Output`).

**Re-exporting** with `pub use` publishes an item at a new, shorter path:

```rust
pub use drivers::led::Led;    // users write `task::Led`, not `task::drivers::led::Led`
```

Your internal layout can change later without breaking users. `esp_hal::prelude::*` and `embassy_executor::Spawner` are re-exports like this.

```book
[7.4 The use Keyword](https://doc.rust-lang.org/book/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html)
```

---

# Splitting modules into files

In this task everything sits in one `lib.rs` with inline `mod name { … }` blocks. In a real project, each module gets its own file:

```text
src/
├── lib.rs           mod pac; pub mod hal; pub mod drivers; pub mod app;
├── pac.rs
├── hal.rs           pub mod gpio;
├── hal/
│   └── gpio.rs
├── drivers.rs       pub mod led;
├── drivers/
│   └── led.rs
└── app.rs
```

- `mod gpio;` (with a semicolon) inside `hal.rs` tells the compiler: the body is in `src/hal/gpio.rs` (or, older style, `src/hal/gpio/mod.rs`).
- Moving code into files changes **nothing** about paths or visibility. `crate::hal::gpio::Output` stays the same.
- Only the crate root and `mod` declarations decide what's compiled; a `.rs` file nobody declares is ignored.

```book
[7.5 Separating Modules into Different Files](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html)
```

---

# Recap

- Package (`Cargo.toml`) → crates (`lib.rs`, `main.rs`) → module tree rooted at `crate`.
- **Private by default.** `pub` opens one item; struct fields need their own `pub`; `pub(crate)` / `pub(super)` for narrower access.
- Paths: `crate::` absolute, `super::` parent, `self::` current.
- `use` makes a shortcut; `pub use` re-exports at a nicer path.
- Layer firmware PAC → HAL → driver → app, and let visibility keep each layer away from the registers it shouldn't touch.

**Task:** the starter's layers can't see each other and doesn't compile. Open exactly the right boundaries with `pub`, add the `use super::…` lines, re-export `Led` at the crate root, and implement the pin, LED and heartbeat logic for the SuperMini's active-low LED on GPIO8.
