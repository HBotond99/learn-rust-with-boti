# Task: a safe register layer for the ESP32-C3 GPIO block

The tests allocate 16 words (0x40 bytes) of "peripheral memory" and play the role of the GPIO hardware: after each step they apply the W1TS/W1TC registers to `GPIO_OUT`, like the silicon does. Your code only sees a raw `*mut u32`.

## 1 · `Reg`: `unsafe fn new(ptr)`, `read`, `write`, `modify(f)`
- `new` just stores the pointer. It is `unsafe` because the caller promises the pointer is valid.
- `read` / `write` use **`core::ptr::read_volatile` / `write_volatile`** inside `unsafe` blocks, each with a `// SAFETY:` comment.
- `modify(f)` reads the register, calls `f(old)` and writes the result back.

## 2 · `set_bits(reg, mask, value)` and `get_bits(reg, mask) -> u32`
`mask` selects a contiguous bit field, e.g. `0x0000_0F00` = bits 8..=11.
- `set_bits` shifts `value` up to the field's lowest bit, **truncates** it to the field and leaves all other bits unchanged. `set_bits(r, 0xF00, 5)` on `0xFFFF_FFFF` gives `0xFFFF_F5FF`.
- `get_bits` returns the field shifted down to bit 0.
- `mask == 0`: `set_bits` changes nothing and `get_bits` returns `0` (careful: `0u32.trailing_zeros()` is 32, and `x << 32` overflows).

## 3 · `GpioOut`
- `unsafe fn new(base)` builds four `Reg`s at byte offsets `GPIO_OUT` (0x04), `GPIO_OUT_W1TS` (0x08), `GPIO_OUT_W1TC` (0x0C) and `GPIO_ENABLE_W1TS` (0x24) from `base`.
- `enable_output(pin)` writes `1 << pin` to `GPIO_ENABLE_W1TS`.
- `set_high(pin)` writes `1 << pin` to `GPIO_OUT_W1TS`; `set_low(pin)` writes it to `GPIO_OUT_W1TC`. **Never** read-modify-write `GPIO_OUT`.
- `is_set_high(pin)` reads bit `pin` of `GPIO_OUT`.
- `toggle(pin)`: if high, `set_low`, else `set_high`.
- The ESP32-C3 has GPIO0..=21. Any `pin >= 22` must **panic** with a message containing `GPIO{pin}` (e.g. `"GPIO22 does not exist"`).

```hint
`*mut u32` is `Copy`, so `Reg` can derive `Clone, Copy`. Reading:

    pub fn read(&self) -> u32 {
        // SAFETY: `new`'s contract guarantees `ptr` is valid and aligned.
        unsafe { ptr::read_volatile(self.ptr) }
    }
```

```hint
For the field: `let shift = mask.trailing_zeros();` then `(old & !mask) | ((value << shift) & mask)`. The final `& mask` does the truncation. Return early when `mask == 0`.
```

```hint
`base.byte_add(0x08)` moves a `*mut u32` by **bytes** (`base.add(2)` would move by 2 *elements*, the same place here). Both are unsafe, so `GpioOut::new` needs an `unsafe { }` block inside, even though it is an `unsafe fn` (edition 2024).
```

```hint
Write a private helper `fn mask(pin: u8) -> u32` that does the `assert!(pin < 22, "GPIO{pin} does not exist …")` and returns `1 << pin`, and use it in every method.
```
