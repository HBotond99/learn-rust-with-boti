// ▶ Run (F5) starts here. This example main() uses your Pid to control a motor and draws what happens.
// Move the sliders under the Run output to retune the controller: the program runs again each time.
// A method you haven't written yet stops the program with "not yet implemented" — that's expected.
// The checker ignores main(), so change it freely.
fn main() {
    // the gains from the task are the defaults; boti::slider gives back the slider's current value
    let kp = boti::slider("kp", 0.02, 0.0, 0.1) as f32;
    let ki = boti::slider("ki", 2.0, 0.0, 10.0) as f32;
    let kd = boti::slider("kd", 0.00002, 0.0, 0.0002) as f32;
    let setpoint = boti::slider("setpoint (rad/s)", 1000.0, 100.0, 1100.0) as f32;
    let load = boti::slider("load step at 400 ms", 150.0, 0.0, 400.0) as f32;

    // 1 and 2: a 1 kHz controller driving a ±12 V motor driver
    let dt = 0.001;
    let mut pid = Pid::new(kp, ki, kd, dt).with_limits(-12.0, 12.0);

    // 3: close the loop around the motor from the tests: τ·dω/dt = K·u − ω − load
    let (k, tau) = (100.0, 0.02); // 100 rad/s per volt, 20 ms time constant
    let mut speed = 0.0f32;
    let (mut speeds, mut volts) = (Vec::new(), Vec::new());
    for ms in 0..600 {
        let u = pid.update(setpoint, speed);
        let torque = if ms >= 400 { load } else { 0.0 };
        speed += dt * (k * u - speed - torque) / tau;
        speeds.push(speed);
        volts.push(u);
    }

    boti::chart("Motor speed")
        .x_label("time (ms)")
        .y_label("rad/s")
        .x_range(0.0, 600.0)
        .line("speed ω", &speeds)
        .hline(setpoint, "setpoint")
        .show();
    boti::chart("Controller output (your update())")
        .x_label("time (ms)")
        .y_label("V")
        .x_range(0.0, 600.0)
        .line("voltage", &volts)
        .hline(12.0, "+12 V limit")
        .hline(-12.0, "−12 V limit")
        .show();

    // how well did it do? (the task's spec: overshoot < 5 %, settled within ±2 % in < 60 ms)
    let peak = speeds[..400].iter().cloned().fold(f32::MIN, f32::max);
    let overshoot = ((peak - setpoint) / setpoint * 100.0).max(0.0); // never reaching the setpoint is 0 % overshoot
    let settle_ms = (0..400).rev().find(|&i| (speeds[i] - setpoint).abs() > 0.02 * setpoint).map_or(0, |i| i + 1);
    let mark = |ok: bool| if ok { "✓" } else { "✗" };
    println!("overshoot:     {overshoot:5.1} %   {} (spec: below 5 %)", mark(overshoot < 5.0));
    println!("settling time: {settle_ms:5} ms  {} (spec: below 60 ms)", mark(settle_ms < 60));
    println!("speed at the end: {:.0} rad/s (setpoint {setpoint:.0})", speeds[599]);

    // 4 and 5: the integral holds the voltage that fights the load; reset() clears it
    println!("integral() at the end = {:.3}", pid.integral());
    pid.reset();
    println!("after reset(): integral() = {}", pid.integral());
}
