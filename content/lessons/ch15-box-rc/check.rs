use std::cell::RefCell;
use std::rc::Rc;
use task::*;

fn viz(name: &str, json: String) {
    if let Ok(dir) = std::env::var("VIZ_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")), json);
    }
}

fn join(v: &[f32]) -> String {
    v.iter()
        .map(|x| if x.is_finite() { format!("{x:.3}") } else { "null".into() })
        .collect::<Vec<_>>()
        .join(",")
}

fn b(e: Expr) -> Box<Expr> {
    Box::new(e)
}

/// 0.8·x + 0.3·x·x + 0.1 — a sensor with a mild quadratic nonlinearity
fn sensor_model() -> Expr {
    Expr::Add(
        b(Expr::Add(b(Expr::Gain(0.8, b(Expr::Input))), b(Expr::Gain(0.3, b(Expr::Mul(b(Expr::Input), b(Expr::Input))))))),
        b(Expr::Const(0.1)),
    )
}

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

#[test]
fn expression_tree_evaluates_per_sample() {
    assert_eq!(Expr::Const(2.5).eval(9.0), 2.5, "a constant ignores the input");
    assert_eq!(Expr::Input.eval(9.0), 9.0);
    assert_eq!(Expr::Gain(-2.0, b(Expr::Input)).eval(3.0), -6.0);
    let model = sensor_model();
    assert!((model.eval(2.0) - 2.9).abs() < 1e-5, "0.8·2 + 0.3·4 + 0.1 = 2.9, got {}", model.eval(2.0));

    let input: Vec<f32> = (0..200).map(|n| (2.0 * std::f32::consts::PI * n as f32 / 100.0).sin()).collect();
    let output: Vec<f32> = input.iter().map(|&x| model.eval(x)).collect();
    viz(
        "1_expr",
        format!(
            r#"{{"kind":"plot","title":"Your Expr::eval(): 0.8·x + 0.3·x² + 0.1 applied to a sine","xLabel":"sample","series":[{{"name":"input x","data":[{}]}},{{"name":"output","data":[{}]}}]}}"#,
            join(&input),
            join(&output)
        ),
    );
    assert!((output[25] - 1.2).abs() < 1e-4, "peak: 0.8 + 0.3 + 0.1 = 1.2, got {}", output[25]);
}

#[test]
fn node_count_walks_the_whole_tree() {
    assert_eq!(Expr::Input.node_count(), 1);
    assert_eq!(Expr::Gain(2.0, b(Expr::Const(1.0))).node_count(), 2);
    assert_eq!(sensor_model().node_count(), 9, "Add, Add, Gain, Input, Gain, Mul, Input, Input, Const = 9 nodes");
}

#[test]
fn constant_folding_simplifies_bottom_up() {
    // (2 + 3) · 4  →  20
    let e = Expr::Mul(b(Expr::Add(b(Expr::Const(2.0)), b(Expr::Const(3.0)))), b(Expr::Const(4.0)));
    assert_eq!(e.fold_constants(), Expr::Const(20.0), "children must be folded first, then the parent");

    // Gain(0.5, 2 · 3) + x  →  Add(Const 3, Input)
    let e = Expr::Add(b(Expr::Gain(0.5, b(Expr::Mul(b(Expr::Const(2.0)), b(Expr::Const(3.0)))))), b(Expr::Input));
    assert_eq!(e.fold_constants(), Expr::Add(b(Expr::Const(3.0)), b(Expr::Input)), "the Input branch stays, the constant branch folds");

    let model = sensor_model();
    let folded = model.clone().fold_constants();
    assert_eq!(folded, model, "nothing to fold when every constant meets the Input");
}

#[test]
fn sample_buffer_derefs_to_a_slice() {
    let mut buf = SampleBuf::zeroed(64);
    assert_eq!(buf.len(), 64, "len() is a slice method, reached through Deref");
    assert!(buf.iter().all(|&s| s == 0.0), "zeroed() must fill with 0.0");
    buf[0] = 3.0;
    buf[63] = -4.0;
    for s in buf[1..63].iter_mut() {
        *s = 0.0;
    }
    let r = rms(&buf); // &SampleBuf coerces to &[f32]
    assert!((r - (25.0f32 / 64.0).sqrt()).abs() < 1e-5, "writes through DerefMut must land in the buffer, rms = {r}");
}

#[test]
fn motor_guard_switches_off_at_end_of_scope() {
    let log = new_log();
    {
        let _pump = MotorGuard::start("pump", &log);
        assert_eq!(*log.borrow(), vec!["pump on"], "start() logs \"<name> on\"");
        assert_eq!(Rc::strong_count(&log), 2, "the guard must hold its own Rc clone of the log");
    }
    assert_eq!(*log.borrow(), vec!["pump on", "pump off"], "Drop must log \"<name> off\" when the guard goes out of scope");
    assert_eq!(Rc::strong_count(&log), 1, "dropping the guard releases its Rc");
}

#[test]
fn guards_drop_in_reverse_order_and_on_drop_call() {
    let log = new_log();
    {
        let feed = MotorGuard::start("feed", &log);
        let _mixer = MotorGuard::start("mixer", &log);
        drop(feed); // explicit early stop
        log.borrow_mut().push("checkpoint".to_string());
        let _fan = MotorGuard::start("fan", &log);
    }
    assert_eq!(
        *log.borrow(),
        vec!["feed on", "mixer on", "feed off", "checkpoint", "fan on", "fan off", "mixer off"],
        "drop(x) stops early; the rest are dropped in reverse order of declaration"
    );

    let log = new_log();
    let _ = MotorGuard::start("oops", &log);
    assert_eq!(*log.borrow(), vec!["oops on", "oops off"], "`let _ =` doesn't bind: the guard is dropped immediately!");
}

#[test]
fn motor_guard_switches_off_when_control_code_panics() {
    let log = new_log();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _infusion = MotorGuard::start("infusion", &log);
        panic!("occlusion sensor fault (expected in this test)");
    }));
    assert!(result.is_err());
    assert_eq!(*log.borrow(), vec!["infusion on", "infusion off"], "Drop runs during panic unwinding: fail-safe motor off");
}

#[test]
fn channels_share_one_calibration_table() {
    let table = Rc::new(CalTable { offsets_mv: vec![12, -8, 0, 25] });
    assert_eq!(table_users(&table), 1);
    let ch0 = Channel::new(&table, 0);
    let ch1 = Channel::new(&table, 1);
    let ch3 = Channel::new(&table, 3);
    assert_eq!(table_users(&table), 4, "each channel holds an Rc clone: 1 + 3 owners");
    assert_eq!(ch0.correct(1000), 988, "1000 mV - 12 mV offset");
    assert_eq!(ch1.correct(1000), 1008, "1000 mV - (-8 mV)");
    assert_eq!(ch3.correct(25), 0);
    drop(ch0);
    drop(ch1);
    assert_eq!(table_users(&table), 2, "dropping channels decrements the count");
    drop(table);
    assert_eq!(ch3.correct(100), 75, "ch3 still owns the table after the original handle is gone");
}
