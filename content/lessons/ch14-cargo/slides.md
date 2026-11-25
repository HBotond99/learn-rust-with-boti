# Release profiles

Cargo has two built-in **profiles**: `dev` (`cargo build`) and `release` (`cargo build --release`). Each is a set of compiler settings you can override in `Cargo.toml`:

```toml
[profile.dev]
opt-level = 0        # fast compiles, slow code, overflow checks ON

[profile.release]
opt-level = 3        # slow compiles, fast code, overflow checks OFF
```

| setting | dev default | release default |
|---|---|---|
| `opt-level` | `0` | `3` |
| `debug` (debug info) | `true` | `false` |
| `debug-assertions` / `overflow-checks` | on | off |
| `lto` | off | off ("thin local") |
| `codegen-units` | 256 | 16 |
| `panic` | `"unwind"` | `"unwind"` |

```book
[14.1 Release profiles](https://doc.rust-lang.org/book/ch14-01-release-profiles.html) · [Cargo reference: profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
```

---

# A size-optimised firmware profile

On a microcontroller, **flash size** and **timing** both matter. Typical ESP32-C3 settings:

```toml
[profile.dev]
opt-level = "s"          # an unoptimised build can be too slow and too big to flash

[profile.release]
opt-level = "s"          # optimise for size ("z" = even smaller, maybe slower)
lto = "fat"              # link-time optimisation across ALL crates
codegen-units = 1        # one unit: better inlining, smaller code, slower build
panic = "abort"          # no unwinding tables (no_std firmware can't unwind anyway)
debug = 2                # full debug info: lives in the ELF on your PC, NOT in flash
overflow-checks = false
```

```why
`debug = 2` costs **nothing** on the chip: debug info stays in the ELF file, and only the code and data sections are flashed. Keep it on, so a debugger or `espflash monitor` can turn a crash address back into a file and line.
```

```eng
`opt-level = "z"` vs `"s"` is a classic **size/speed trade-off**. Measure it (`cargo size`, `cargo bloat`) and don't guess. LTO plus one codegen unit often saves 20–40 % of flash on its own.
```

---

# Features: one crate, many boards

**Features** are named compile-time switches, declared in `Cargo.toml` and tested in code with `cfg`:

```toml
[features]
default = ["esp32c3"]
esp32c3 = ["esp-hal/esp32c3"]     # enabling ours enables the HAL's chip feature
esp32s3 = ["esp-hal/esp32s3"]
defmt   = ["dep:defmt"]           # an optional dependency
```

```rust
#[cfg(feature = "esp32c3")]
pub const LED_PIN: u8 = 8;
#[cfg(feature = "esp32s3")]
pub const LED_PIN: u8 = 48;

#[cfg(feature = "defmt")]
defmt::info!("ADC = {}", raw);
```

```text
cargo build --release --no-default-features --features esp32s3
```

Rule: features should be **additive**. Code compiled with two features on must still build, because Cargo unifies features across the whole dependency graph. Mutually exclusive "pick one chip" features need a `compile_error!` guard.

[Cargo reference: features](https://doc.rust-lang.org/cargo/reference/features.html)

---

# `#[cfg]` vs `cfg!()` vs traits

```rust
#[cfg(target_arch = "riscv32")]      // attribute: the item doesn't exist otherwise
fn read_cycle_counter() -> u32 { /* csrr mcycle */ 0 }

let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
// cfg!() is a plain bool: BOTH branches must compile on every target
```

A type-safe alternative to `#[cfg]` soup: describe each board as a **type with associated constants**.

```rust
pub trait Board {
    const NAME: &'static str;
    const LED_PIN: u8;
    const LED_ACTIVE_LOW: bool;
}

pub struct Esp32C3SuperMini;
impl Board for Esp32C3SuperMini {
    const NAME: &'static str = "ESP32-C3 SuperMini";
    const LED_PIN: u8 = 8;
    const LED_ACTIVE_LOW: bool = true;
}

fn led_level<B: Board>(on: bool) -> bool { on != B::LED_ACTIVE_LOW }
```

Generic code over `B: Board` is monomorphised: `B::LED_PIN` becomes a literal `8` in the machine code.

---

# `const fn`: computed by the compiler

A `const fn` can run **at compile time** when its inputs are constants. Loops, `if`, `match` and `Option` are all allowed.

```rust
pub const fn adc_lsb_uv(vref_mv: u32, bits: u8) -> u32 {
    (vref_mv as u64 * 1000 / (1u64 << bits)) as u32
}

const LSB_UV: u32 = adc_lsb_uv(3300, 12);          // = 805, in flash, zero runtime cost
const TIMER: Option<(u32, u16)> = timer_config(160_000_000, 1_000);

// a compile-time assertion: the build fails if the timer can't hit 1 kHz
const _: () = assert!(TIMER.is_some(), "1 kHz tick not reachable with a 16-bit reload");
```

```why
In C, derived constants are `#define` macros with no types, or values computed at boot. A `const fn` gives you **typed, tested** functions whose results are baked into flash. If a pin map or clock setting is impossible, it's a **build error**, not a field failure.
```

---

# Documentation that is tested

```rust
//! Board support for the ESP32-C3 SuperMini.     ← describes the whole crate/module

/// Size of one ADC step in microvolts.            ← describes the next item
///
/// # Examples
///
/// ```
/// use task::adc_lsb_uv;
/// assert_eq!(adc_lsb_uv(3300, 12), 805);
/// ```
pub const fn adc_lsb_uv(vref_mv: u32, bits: u8) -> u32 { /* … */ }
```

- `cargo doc --open` renders HTML docs for your crate **and all dependencies**. Docs for esp-hal live on `docs.espressif.com/projects/rust`, and other crates on `docs.rs`.
- Code blocks in `///` comments are **doc tests**: `cargo test` compiles and runs them. Examples can't silently rot.
- Common sections: `# Examples`, `# Panics`, `# Errors`, `# Safety` (required on `unsafe fn`).
- `cargo publish` uploads to crates.io (needs `license`, `description`). Versions are permanent; `cargo yank` only hides one from new users.

```book
[14.2 Publishing to crates.io](https://doc.rust-lang.org/book/ch14-02-publishing-to-crates-io.html)
```

---

# Workspaces: firmware + tools + shared logic

```text
pump/
├── Cargo.toml          [workspace] members = ["core", "tools"]
├── core/               #![no_std] control logic, unit-tested on the PC
├── tools/              host CLI: log decoder, calibration fitter (std)
└── firmware/           ESP32-C3 binary, own target in .cargo/config.toml
```

```toml
# pump/Cargo.toml
[workspace]
members = ["core", "tools"]
exclude = ["firmware"]          # built separately for riscv32imc-unknown-none-elf
resolver = "3"

[workspace.dependencies]
heapless = "0.8"                # one version, shared by every member
```

All members share one `Cargo.lock` and one `target/` directory. Embedded projects often keep the firmware crate outside the workspace (or in its own), because it builds for a different target than the host tools.

```book
[14.3 Cargo workspaces](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html)
```

---

# `cargo install` and cargo subcommands

`cargo install <crate>` builds a binary from crates.io into `~/.cargo/bin`. Any binary named `cargo-something` becomes `cargo something`:

```text
cargo install espflash cargo-espflash   # flash + serial monitor for ESP32 chips
cargo espflash flash --release --monitor
cargo install probe-rs-tools            # debug probe: flash, RTT logs, GDB
cargo install cargo-binutils            # cargo size, cargo objdump
cargo install cargo-bloat               # which functions eat your flash?
cargo size --release -- -A
```

```book
[14.4 cargo install](https://doc.rust-lang.org/book/ch14-04-installing-binaries.html) · [14.5 Extending Cargo](https://doc.rust-lang.org/book/ch14-05-extending-cargo.html)
```

---

# Recap

- Profiles: `dev` vs `release`, overridden in `[profile.*]`. Firmware: `opt-level = "s"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, keep `debug = 2`.
- Features select boards and optional dependencies. Test them with `#[cfg(feature = "…")]`. Keep them additive.
- `#[cfg]` removes items; `cfg!()` is a bool. Traits with associated consts make board configs type-safe.
- `const fn` computes derived constants at compile time; `const _: () = assert!(…)` fails the build early.
- `///` docs with examples are tested by `cargo test`. Workspaces share a lock file and target dir.

**Task:** describe two boards with associated constants, compute ADC resolution and timer settings with `const fn`, and report the build configuration with `cfg!`.
