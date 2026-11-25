# `match`: compare a value against patterns

```rust
fn led_colour(state: &PumpState) -> Colour {
    match state {
        PumpState::Idle => Colour::Off,
        PumpState::Priming { .. } => Colour::Blue,
        PumpState::Infusing { .. } => Colour::Green,
        PumpState::Alarm(_) => Colour::Red,
    }
}
```

- `match` is an **expression**: the chosen arm's value is the result, and all arms have the same type.
- Arms are tried **top to bottom**; the first matching pattern wins.
- A pattern can be a variant, a literal (`3`), a range (`0..=9`), a tuple, a wildcard `_`, or a combination.

```why
`match` is a `switch` that the compiler **checks**. It knows every variant of your enum, so it can prove that each one is handled. You can't fall through into the wrong case, and there's no forgotten `break`.
```

```book
[6.2 The match Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html) · [6.3 Concise Control Flow with if let and let else](https://doc.rust-lang.org/book/ch06-03-if-let.html)
```

---

# Patterns bind values

A pattern can **take apart** a variant and give names to the pieces:

```rust
match state {
    PumpState::Infusing { rate_ml_h, remaining_ml } => {
        println!("{rate_ml_h} ml/h, {remaining_ml} ml to go");
    }
    PumpState::Infusing { rate_ml_h: r, .. } => { /* rename a field, ignore the rest */ }
    PumpState::Alarm(AlarmKind::Occlusion { kpa }) => {   // nested patterns
        println!("occlusion at {kpa} kPa");
    }
    PumpState::Alarm(kind) => println!("{kind:?}"),
    _ => {}
}
```

- `{ field }` binds a field to a variable of the same name; `{ field: name }` renames it; `..` ignores the remaining fields.
- Patterns nest as deep as the data: `Alarm(Occlusion { kpa })` reaches two enums deep.
- Matching on a **reference** (`match &state` or `&self`) binds references, so you don't move anything out.

---

# Exhaustiveness is a safety argument

Add a `Paused` variant to `PumpState` and every `match` that doesn't handle it stops compiling:

```text
error[E0004]: non-exhaustive patterns: `&PumpState::Paused { .. }` not covered
  --> src/lib.rs:42:11
   |
42 |     match state {
   |           ^^^^^ pattern `&PumpState::Paused { .. }` not covered
```

The compiler gives you a list of **every place** that must decide what "paused" means: is the motor on, which LED colour, which display text?

```eng
Medical device software (IEC 62304) and functional safety standards ask you to show that **every state reacts to every event in a specified way**. In C, a `switch` with `default:` silently absorbs a new state. In Rust, an exhaustive `match` without `_` is a machine-checked part of that argument. For safety-relevant functions, **avoid `_`** and list the variants explicitly.
```

---

# `_`, `|`, guards: shaping the arms

```rust
match (state, event) {                                   // match on a tuple
    (PumpState::Priming { .. } | PumpState::Infusing { .. }, Event::AirDetected)
        => PumpState::Alarm(AlarmKind::AirInLine),       // `|` = or-pattern

    (PumpState::Infusing { .. }, Event::Pressure { kpa }) if kpa > OCCLUSION_KPA
        => PumpState::Alarm(AlarmKind::Occlusion { kpa }),   // `if` = match guard

    (s @ PumpState::Alarm(_), _) => s,                   // `@` binds the whole value

    (s, _) => s,                                         // catch-all: anything else
}
```

- **Tuple patterns** turn a state machine into a readable `(state, event) → next` table.
- `_` matches anything and binds nothing; a plain name (`s`) matches anything and binds it.
- A **guard** `if cond` adds a condition. Guards don't count for exhaustiveness, so the compiler still needs an arm for the "guard false" case.
- Order matters: a catch-all arm above other arms makes them unreachable (the compiler warns).

---

# `if let`: when only one pattern matters

```rust
// match version: noisy when only one arm does something
match state {
    PumpState::Alarm(kind) => sound_buzzer(kind),
    _ => (),
}

// if let version
if let PumpState::Alarm(kind) = state {
    sound_buzzer(kind);
} else {
    buzzer_off();
}
```

- `if let PATTERN = value { … }` runs the block only if the pattern matches, with the bindings in scope.
- The trade-off: `if let` is **not exhaustive**. That's fine for "do something only in this case", but not for the decisions that must consider every state.

---

# `let … else`: stay on the happy path

When a function can only continue if a value has a certain shape, bind it **or leave**:

```rust
fn alarm_message(state: &PumpState) -> Option<String> {
    let PumpState::Alarm(kind) = state else {
        return None;                      // must diverge: return, break, continue, panic
    };
    // `kind` is in scope for the rest of the function, with no extra nesting
    Some(match kind {
        AlarmKind::Occlusion { kpa } => format!("OCCLUSION {kpa:.0} kPa"),
        AlarmKind::AirInLine => String::from("AIR IN LINE"),
    })
}
```

- The `else` block **must not** fall through. The compiler checks that it diverges.
- It replaces deeply nested `if let` pyramids: guard clauses at the top, real work below.

---

# The pump state machine

```text
Idle ──Prime──▶ Priming ──(primed)──▶ Ready ──Start──▶ Infusing ──(VTBI done)──▶ Complete
                                                         │  ▲
                                                   Pause │  │ Resume
                                                         ▼  │
                                                        Paused

Priming / Infusing ──AirDetected──────▶ Alarm(AirInLine)       ──AlarmAck──▶ Idle
Infusing ───────────Pressure > 80 kPa─▶ Alarm(Occlusion{kpa})  ──AlarmAck──▶ Ready
```

- **Alarms latch.** Only `AlarmAck` leaves an alarm, and it isn't the same for both: air in the line means the line must be re-primed (→ `Idle`), an occlusion that has been cleared keeps the primed line (→ `Ready`).
- `Stop` aborts everything **except** an alarm: an alarm must be acknowledged by a person.
- Events that make no sense in the current state (Resume while Idle) leave the state unchanged.

```eng
Because `next(state, event)` is a pure function, you can test every path on the PC, including faults you can't safely produce on real hardware. That's exactly what the hidden tests do.
```

---

# Recap

- `match` tries patterns top to bottom, is an expression, and must be **exhaustive**.
- Patterns bind: `Infusing { rate_ml_h, .. }`, nested `Alarm(Occlusion { kpa })`, `s @ …` for the whole value.
- `_` and catch-all names silence exhaustiveness. Avoid them where a new variant must force a decision.
- `|` combines patterns, `if` guards add conditions, `(a, b)` tuples make transition tables.
- `if let` for one interesting case; `let PATTERN = v else { return … };` for guard clauses.

**Task:** implement `next(state, event)` for the infusion pump, plus `motor_enabled` (exhaustive, no `_`), `remaining_ml` (`if let` with an or-pattern) and `alarm_message` (`let … else`). The tests drive full scenarios, including an occlusion alarm.
