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

fn close(a: f32, b: f32, rel: f32) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-12)
}

/// small brushed motor: 2 Ω, 1 mH, k = 0.01 V·s/rad, J = 1e-6 kg·m², b = 1e-6 N·m·s
fn demo() -> DcMotor {
    DcMotor { r_ohm: 2.0, l_h: 0.001, ke: 0.01, kt: 0.01, j: 1e-6, b: 1e-6 }
}

const DT: f32 = 1e-4;

/// run `steps` Euler steps at constant voltage, returning (speed, current) traces
fn run(m: &DcMotor, v: Volts, steps: usize) -> (Vec<f32>, Vec<f32>) {
    let mut s = MotorState { current: Amps(0.0), speed: RadPerSec(0.0) };
    let (mut w, mut i) = (Vec::new(), Vec::new());
    for _ in 0..steps {
        s = euler_step(m, s, v, DT);
        w.push(s.speed.0);
        i.push(s.current.0);
    }
    (w, i)
}

#[test]
fn motor_from_datasheet_fills_every_field() {
    let m = motor_from_datasheet(2.0, 0.001, 0.01, 1e-6, 3e-6);
    assert_eq!(m.r_ohm, 2.0, "r_ohm");
    assert_eq!(m.l_h, 0.001, "l_h");
    assert_eq!(m.ke, 0.01, "ke must be k");
    assert_eq!(m.kt, 0.01, "kt must also be k (Kt = Ke in SI units)");
    assert_eq!(m.j, 1e-6, "j");
    assert_eq!(m.b, 3e-6, "b");
}

#[test]
fn flywheel_changes_only_the_inertia() {
    let base = demo();
    let loaded = with_extra_inertia(base, 4e-6);
    assert!(close(loaded.j, 5e-6, 1e-6), "J should be 1e-6 + 4e-6 = 5e-6, got {}", loaded.j);
    assert_eq!(DcMotor { j: base.j, ..loaded }, base, "every field except j must be copied from base");
    assert_eq!(base.j, 1e-6, "the original motor is unchanged (f32 fields are Copy)");
}

#[test]
fn stall_current_is_voltage_over_resistance() {
    let i: Amps = stall_current(&demo(), Volts(12.0));
    assert!(close(i.0, 6.0, 1e-6), "12 V / 2 Ω = 6 A, got {:?}", i);
    let i = stall_current(&demo(), Volts(0.0));
    assert_eq!(i, Amps(0.0), "no voltage, no current");
}

#[test]
fn steady_state_speed_includes_friction() {
    let w = steady_state_speed(&demo(), Volts(12.0));
    // 0.01·12 / (2·1e-6 + 0.01·0.01) = 0.12 / 1.02e-4
    assert!(close(w.0, 1176.47, 1e-4), "expected ≈ 1176.5 rad/s, got {:?}", w);
    let frictionless = DcMotor { b: 0.0, ..demo() };
    let w0 = steady_state_speed(&frictionless, Volts(12.0));
    assert!(close(w0.0, 1200.0, 1e-5), "with b = 0 the no-load speed is V / Ke = 1200 rad/s, got {:?}", w0);
}

#[test]
fn elapsed_survives_the_timer_wrap() {
    assert_eq!(elapsed(Millis(1_000), Millis(1_250)), Millis(250));
    assert_eq!(
        elapsed(Millis(u32::MAX - 9), Millis(5)),
        Millis(15),
        "the counter wrapped: 10 ticks to reach 0, then 5 more"
    );
}

#[test]
fn euler_step_uses_the_old_state() {
    let m = demo();
    let s0 = MotorState { current: Amps(0.0), speed: RadPerSec(0.0) };
    let s1 = euler_step(&m, s0, Volts(12.0), DT);
    assert!(close(s1.current.0, 1.2, 1e-4), "step 1: i = dt·V/L = 1e-4·12/1e-3 = 1.2 A, got {:?}", s1.current);
    assert_eq!(s1.speed, RadPerSec(0.0), "step 1: ω must still be 0, because dω/dt uses the OLD current (0 A)");
    let s2 = euler_step(&m, s1, Volts(12.0), DT);
    assert!(close(s2.speed.0, 1.2, 1e-4), "step 2: ω = dt·Kt·i/J = 1e-4·0.01·1.2/1e-6 = 1.2 rad/s, got {:?}", s2.speed);
    assert!(close(s2.current.0, 2.16, 1e-4), "step 2: i = 1.2 + 1e-4·(12 − 2·1.2)/1e-3 = 2.16 A, got {:?}", s2.current);
}

#[test]
fn step_response_settles_at_the_no_load_speed() {
    let m = demo();
    let (w, i) = run(&m, Volts(12.0), 2000); // 0.2 s
    let (w2, _) = run(&with_extra_inertia(m, 4e-6), Volts(12.0), 2000);
    let pick = |v: &[f32], scale: f32| v.iter().step_by(10).map(|x| x * scale).collect::<Vec<_>>();
    viz(
        "1_motor_step",
        format!(
            r#"{{"kind":"plot","title":"12 V step into your DcMotor (forward Euler, dt = 0.1 ms)","xLabel":"time (ms)","yLabel":"rad/s  ·  A×100","series":[{{"name":"speed ω (rad/s)","data":[{}]}},{{"name":"speed with flywheel","data":[{}]}},{{"name":"current ×100 (A)","data":[{}]}}],"hlines":[{{"y":1176.5,"label":"ω_ss"}}]}}"#,
            join(&pick(&w, 1.0)),
            join(&pick(&w2, 1.0)),
            join(&pick(&i, 100.0))
        ),
    );
    let w_ss = steady_state_speed(&m, Volts(12.0)).0;
    let w_end = *w.last().unwrap();
    assert!(close(w_end, w_ss, 0.01), "after 0.2 s the speed should be within 1 % of {w_ss:.1} rad/s, got {w_end:.1}");
    let i_peak = i.iter().cloned().fold(0.0f32, f32::max);
    assert!(i_peak > 3.0 && i_peak < 6.0, "inrush current should peak between 3 A and the 6 A stall current, got {i_peak:.2} A");
    assert!(i.last().unwrap().abs() < 0.2, "at speed, back-EMF cancels most of the supply: current should drop below 0.2 A");
    assert!(w2[100] < w[100] * 0.5, "with 5× the inertia the motor must accelerate much slower (ω at 10 ms: {:.0} vs {:.0})", w2[100], w[100]);
}
