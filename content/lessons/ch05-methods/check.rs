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

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4 * b.abs().max(1.0)
}

#[test]
fn new_controller_is_pure_p_on_the_first_step() {
    let mut pid = Pid::new(2.0, 0.0, 5.0, 0.01);
    let u = pid.update(10.0, 4.0);
    assert!(close(u, 12.0), "kp·e = 2·6 = 12 (no I, and D is 0 on the first update), got {u}");
}

#[test]
fn integral_accumulates_error_times_dt() {
    let mut pid = Pid::new(0.0, 1.0, 0.0, 0.1);
    assert_eq!(pid.integral(), 0.0, "a new controller starts with an empty integral");
    let u1 = pid.update(1.0, 0.0);
    let u2 = pid.update(1.0, 0.0);
    assert!(close(u1, 0.1), "first update: ki·(0 + 1·0.1) = 0.1, got {u1}");
    assert!(close(u2, 0.2), "second update: ki·(0.1 + 0.1) = 0.2, got {u2}");
    assert!(close(pid.integral(), 0.2), "integral() should return Σ e·dt = 0.2, got {}", pid.integral());
}

#[test]
fn derivative_uses_the_change_in_error() {
    let mut pid = Pid::new(0.0, 0.0, 0.5, 0.1);
    let u1 = pid.update(1.0, 0.0);
    assert_eq!(u1, 0.0, "no derivative on the very first update (no previous error yet)");
    let u2 = pid.update(3.0, 0.0);
    assert!(close(u2, 10.0), "kd·(e − e_prev)/dt = 0.5·(3 − 1)/0.1 = 10, got {u2}");
}

#[test]
fn output_is_clamped_to_the_limits() {
    let mut pid = Pid::new(10.0, 0.0, 0.0, 0.01).with_limits(-1.0, 1.0);
    assert_eq!(pid.update(1.0, 0.0), 1.0, "10·1 = 10 must clamp to out_max = 1");
    assert_eq!(pid.update(-1.0, 0.0), -1.0, "10·(−1) = −10 must clamp to out_min = −1");
    assert!(close(pid.update(0.05, 0.0), 0.5), "inside the limits the output passes through");
}

#[test]
fn anti_windup_stops_integrating_while_saturated() {
    let mut pid = Pid::new(0.1, 1.0, 0.0, 0.01).with_limits(-1.0, 1.0);
    // motor stalled: error 10 for 5 s, output pinned at the limit
    for _ in 0..500 {
        let u = pid.update(10.0, 0.0);
        assert!(u <= 1.0, "output must never exceed out_max");
    }
    assert!(
        pid.integral().abs() < 1.0,
        "the integral wound up to {:.1} while the output was saturated; don't store the new integral when it would push further into the limit",
        pid.integral()
    );
    // the measurement overshoots: the controller must react at once
    let u = pid.update(10.0, 10.5);
    assert!(u < 0.0, "after overshoot the output should go negative immediately, got {u} (integrator windup?)");
}

#[test]
fn reset_forgets_history_but_keeps_gains_and_limits() {
    let mut pid = Pid::new(1.0, 1.0, 0.1, 0.1).with_limits(-5.0, 5.0);
    let fresh = pid.clone().update(2.0, 0.0);
    for _ in 0..20 {
        pid.update(2.0, 1.0);
    }
    pid.reset();
    assert_eq!(pid.integral(), 0.0, "reset clears the integral");
    let after = pid.update(2.0, 0.0);
    assert!(close(after, fresh), "after reset the controller must behave like a fresh one: {after} vs {fresh}");
    assert_eq!(pid.update(100.0, 0.0), 5.0, "the limits survive reset");
}

#[test]
fn closed_loop_motor_speed_step_meets_spec() {
    // DC motor speed, first-order model: τ·dω/dt = K·u − ω − load
    const K: f32 = 100.0; // rad/s per volt
    const TAU: f32 = 0.02; // s
    const DT: f32 = 0.001; // 1 kHz control loop
    const SP: f32 = 1000.0; // rad/s
    let mut pid = Pid::new(0.02, 2.0, 0.000_02, DT).with_limits(-12.0, 12.0);
    let (mut w, mut speed, mut volts) = (0.0f32, Vec::new(), Vec::new());
    for k in 0..600 {
        let load = if k >= 400 { 150.0 } else { 0.0 }; // load torque step at 0.4 s
        let u = pid.update(SP, w);
        assert!((-12.0..=12.0).contains(&u), "step {k}: output {u} V is outside the ±12 V driver limit");
        w += DT * (K * u - w - load) / TAU;
        speed.push(w);
        volts.push(u * 50.0);
    }
    let peak = speed[..400].iter().cloned().fold(f32::MIN, f32::max);
    let overshoot = (peak - SP) / SP * 100.0;
    let settle_ms = (0..400).rev().find(|&k| (speed[k] - SP).abs() > 0.02 * SP).map_or(0, |k| k + 1);
    let w_end = *speed.last().unwrap();
    viz(
        "1_speed_loop",
        format!(
            r#"{{"kind":"plot","title":"Motor speed loop with your Pid — overshoot {overshoot:.1} %, 2 % settling {settle_ms} ms","xLabel":"time (ms)","yLabel":"rad/s","series":[{{"name":"speed ω","data":[{}]}},{{"name":"voltage ×50","data":[{}]}}],"hlines":[{{"y":1000,"label":"setpoint"}},{{"y":1020,"label":"+2 %"}},{{"y":980,"label":"−2 %"}}]}}"#,
            join(&speed),
            join(&volts)
        ),
    );
    assert!(overshoot < 5.0, "overshoot {overshoot:.1} % exceeds 5 % — check the anti-windup condition");
    assert!(settle_ms < 60, "settling into ±2 % took {settle_ms} ms, spec is < 60 ms");
    assert!((speed[399] - SP).abs() < 1.0, "steady-state error before the load step: {:.2} rad/s", speed[399] - SP);
    assert!((w_end - SP).abs() < 5.0, "the integral term must reject the load step: ω = {w_end:.1} rad/s at 0.6 s");
}
