// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the sliders under the Run output to change the expression's gain and offset: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let ok = |good: bool, expected: &str| if good { "✓".to_string() } else { format!("✗ expected {expected}") };
    let b = |e: Expr| Box::new(e); // shorter Box::new for building trees

    // 1 · the signal chain 0.5 · (input + 2·3) as a tree of boxed nodes
    let expr = Expr::Gain(0.5, b(Expr::Add(b(Expr::Input), b(Expr::Mul(b(Expr::Const(2.0)), b(Expr::Const(3.0)))))));
    let y = expr.eval(4.0);
    println!("1. 0.5·(x + 2·3).eval(4.0) → {y}  {}", ok((y - 5.0).abs() < 1e-6, "5"));

    // 2 · how many nodes: Gain, Add, Input, Mul, Const, Const
    println!("2. node_count() → {}  {}", expr.node_count(), ok(expr.node_count() == 6, "6"));

    // 3 · fold 2·3 into 6 ahead of time: a smaller tree that computes the same thing
    let folded = expr.fold_constants();
    let want = Expr::Gain(0.5, b(Expr::Add(b(Expr::Input), b(Expr::Const(6.0)))));
    println!("3. fold_constants() → {folded:?}  {}", ok(folded == want, &format!("{want:?}")));
    println!("   now {} nodes, eval(4.0) still → {}", folded.node_count(), folded.eval(4.0));
    // the same kind of tree with values from the sliders, run on 200 samples of a sensor wave
    let gain = boti::slider("gain k", 0.5, -2.0, 2.0) as f32;
    let offset = boti::slider("offset (Const)", 6.0, -10.0, 10.0) as f32;
    let tuned = Expr::Gain(gain, b(Expr::Add(b(Expr::Input), b(Expr::Const(offset)))));
    let input: Vec<f32> = (0..200).map(|n| 3.0 * (n as f32 * 0.0628).sin()).collect();
    let output: Vec<f32> = input.iter().map(|&x| tuned.eval(x)).collect();
    boti::chart("Expr::eval on every sample: k · (x + offset)").x_label("sample").y_label("value")
        .line("input x", &input).line("output", &output).hline(0.0, "0").show();

    // 4 · a sample buffer that behaves like a slice thanks to Deref / DerefMut
    let mut buf = SampleBuf::zeroed(4);
    buf[1] = 0.25; // DerefMut: indexing for writing
    buf[3] = -1.0;
    let peak = |s: &[f32]| s.iter().fold(0.0f32, |m, v| m.max(v.abs())); // a function that wants a &[f32]
    println!("4. SampleBuf::zeroed(4), two writes → {:?}, len {}, peak {}  {}", &buf[..], buf.len(), peak(&buf),
        ok(buf[..] == [0.0, 0.25, 0.0, -1.0] && peak(&buf) == 1.0, "[0.0, 0.25, 0.0, -1.0], peak 1"));

    // 5 · motor guards switch off by themselves when they go out of scope (Drop), newest first
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    {
        let _pump = MotorGuard::start("pump", &log);
        let _fan = MotorGuard::start("fan", &log);
        println!("5. inside the scope: log = {:?}", log.borrow());
    }
    let done = log.borrow().clone();
    println!("   after the scope:  log = {done:?}  {}", ok(done == ["pump on", "fan on", "fan off", "pump off"], "[\"pump on\", \"fan on\", \"fan off\", \"pump off\"]"));

    // 6 · two ADC channels share one calibration table: offsets 12 mV and −8 mV
    let table = Rc::new(CalTable { offsets_mv: vec![12, -8] });
    let ch0 = Channel::new(&table, 0);
    let ch1 = Channel::new(&table, 1);
    let (c0, c1) = (ch0.correct(1500), ch1.correct(1500));
    println!("6. 1500 mV raw → ch0 {c0} mV  {}, ch1 {c1} mV  {}", ok(c0 == 1488, "1488"), ok(c1 == 1508, "1508"));
    let users = table_users(&table);
    println!("   table_users → {users}  {} (main + 2 channels share ONE table)", ok(users == 3, "3"));
    drop(ch1);
    let users = table_users(&table);
    println!("   after drop(ch1) → {users}  {}", ok(users == 2, "2"));
}
