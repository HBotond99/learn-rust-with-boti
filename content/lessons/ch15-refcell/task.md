# Task: shared state, ISRs and sensor trees

## 1 · `MockAlarm` and `check_spo2`
- `MockAlarm::new()` starts with an empty `raised: RefCell<Vec<String>>`.
- `impl AlarmSink for MockAlarm`: `raise(&self, msg)` appends `msg` to `raised`. (The trait takes `&self`, so you need the `RefCell`.)
- `check_spo2(spo2: u8, sink: &impl AlarmSink)`: below `85` raise `"SpO2 critical: <n>%"`, else below `90` raise `"SpO2 low: <n>%"`, otherwise raise nothing.

## 2 · `make_isr(state: &Shared<AdcState>, missed: &Rc<Cell<u32>>) -> impl FnMut(u16)`
Return the "interrupt handler" closure. It keeps its own `Rc` clones. On each call with a raw sample:
- try to **mutably borrow** the state **without panicking** (`try_borrow_mut`).
- If it works: `conversions += 1`; if `pending` already holds a sample, `overruns += 1`; then `pending = Some(raw)`.
- If the state is already borrowed (the main loop is using it): increment `missed` and change nothing else.

## 3 · `take_sample(state: &RefCell<AdcState>) -> Option<u16>`
The main loop's side: take the pending sample out, leaving `None`.

## 4 · A sensor tree with `Weak` parent links
- `Node::new(name) -> Rc<Node>`: no parent, no children.
- `Node::attach(parent: &Rc<Node>, child: &Rc<Node>)`: the child's parent becomes a **`Weak`** to `parent`, and `parent` stores an **`Rc`** clone of the child.
- `node.parent() -> Option<Rc<Node>>`: the parent, if it still exists.
- `node.path() -> String`: names from the root down, joined with `/`, e.g. `"i2c0/imu/accel"`. A node whose parent was dropped is its own root.
- `node.child_names() -> Vec<String>`: the children's names, in attach order.

```hint
For 1, `self.raised.borrow_mut().push(msg.to_string());`. For `check_spo2`, `sink.raise(&format!("SpO2 low: {spo2}%"))`.
```

```hint
For 2, clone both `Rc`s *before* the closure and `move` the clones in:

    let state = Rc::clone(state);
    let missed = Rc::clone(missed);
    move |raw| match state.try_borrow_mut() {
        Ok(mut s) => { /* … */ }
        Err(_) => missed.set(missed.get() + 1),
    }
```

```hint
For 3, `Option::take()` replaces the value with `None` and returns the old one: `state.borrow_mut().pending.take()`.
```

```hint
For 4, `*child.parent.borrow_mut() = Rc::downgrade(parent);` and `parent.children.borrow_mut().push(Rc::clone(child));`. `parent()` is `self.parent.borrow().upgrade()`. For `path()`, recursion is easiest: `match self.parent() { Some(p) => format!("{}/{}", p.path(), self.name), None => self.name.clone() }`.
```
