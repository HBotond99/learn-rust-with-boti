# Task: expression trees, guards & shared calibration

## 1 · `Expr::eval(&self, x: f32) -> f32`
Evaluate the tree for one input sample `x`:
`Const(c)` → `c`, `Input` → `x`, `Add(a, b)` → `a + b`, `Mul(a, b)` → `a · b`, `Gain(k, e)` → `k · e`.

## 2 · `Expr::node_count(&self) -> usize`
Number of nodes in the tree (every variant counts as 1, plus its children).

## 3 · `Expr::fold_constants(self) -> Expr`
Constant folding, bottom-up (fold the children first):
- `Add(Const a, Const b)` → `Const(a + b)`, `Mul(Const a, Const b)` → `Const(a · b)`
- `Gain(k, Const c)` → `Const(k · c)`
- anything else is rebuilt with its folded children. `Input` is never folded.

It takes `self` **by value**, so you can move the children out of their boxes.

## 4 · `SampleBuf` with `Deref` / `DerefMut`
`SampleBuf::zeroed(len)` allocates `len` zeros once. Implement `Deref<Target = [f32]>` and `DerefMut`, so `buf.len()`, `buf[i] = …` and passing `&buf` to a `fn(&[f32])` all work.

## 5 · `MotorGuard`
- `MotorGuard::start(name: &str, log: &Log) -> MotorGuard` pushes `"<name> on"` to the log and keeps a **clone of the `Rc`**.
- `Drop` pushes `"<name> off"`.

`Log` is `Rc<RefCell<Vec<String>>>`, a shared, mutable list. `RefCell` is the next lesson. For now, `log.borrow_mut().push(text)` adds an entry.

## 6 · Shared calibration with `Rc`
- `Channel::new(table: &Rc<CalTable>, index: usize) -> Channel` stores a clone of the `Rc` (not a copy of the table).
- `Channel::correct(&self, raw_mv: i32) -> i32` returns `raw_mv - offsets_mv[index]`.
- `table_users(table: &Rc<CalTable>) -> usize` returns the number of owners (`Rc::strong_count`).

```hint
For 1 and 2, `match self { … }`. In the arms, `a` and `b` are `&Box<Expr>`, and you can call `a.eval(x)` directly: method calls auto-deref through the box.
```

```hint
For 3, fold the children first, then look at the result:

    Expr::Add(a, b) => match (a.fold_constants(), b.fold_constants()) {
        (Expr::Const(x), Expr::Const(y)) => Expr::Const(x + y),
        (a, b) => Expr::Add(Box::new(a), Box::new(b)),
    },

`a.fold_constants()` works on a `Box<Expr>` because `fold_constants` takes `self` and the box is moved and dereferenced (`(*a).fold_constants()`).
```

```hint
For 4, `vec![0.0; len].into_boxed_slice()` gives a `Box<[f32]>`. `deref` returns `&self.data`; `&Box<[f32]>` coerces to `&[f32]`.
```

```hint
For 5 and 6, cloning an `Rc` is `Rc::clone(log)`. It increments the count and points at the same data. In `drop(&mut self)`, use `self.log.borrow_mut().push(format!("{} off", self.name))`.
```
