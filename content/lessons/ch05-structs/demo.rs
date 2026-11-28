// ▶ Run (F5) starts here. This example main() builds a motor with your functions and simulates switching it on.
// Move the sliders under the Run output to change the voltage or add a flywheel: the program runs again each time.
// A function you haven't written yet stops the program with "not yet implemented" — that's expected.
// The checker ignores main(), so change it freely.
fn main() {
    let volts = boti::slider("supply voltage (V)", 12.0, 0.0, 24.0) as f32;
    let flywheel = boti::slider("flywheel inertia (×10⁻⁵ kg·m²)", 0.0, 0.0, 10.0) as f32 * 1.0e-5;

    // 1: a small hobby motor from its datasheet: 2 Ω, 0.5 mH, k = 0.02, J = 10⁻⁵ kg·m², b = 10⁻⁶
    let motor = motor_from_datasheet(2.0, 0.5e-3, 0.02, 1.0e-5, 1.0e-6);
    println!("1. motor_from_datasheet → R = {} Ω, ke = {}, kt = {}, J = {:e} kg·m²", motor.r_ohm, motor.ke, motor.kt, motor.j);

    // 2: bolt on the flywheel from the slider
    let motor = with_extra_inertia(motor, flywheel);
    println!("2. with_extra_inertia   → J = {:e} kg·m²", motor.j);

    // 3 and 4: what to expect at this voltage
    let stall = stall_current(&motor, Volts(volts));
    let top = steady_state_speed(&motor, Volts(volts));
    println!("3. stall_current        → {:.2} A   (the current when the shaft is blocked: V ÷ R)", stall.0);
    println!("4. steady_state_speed   → {:.0} rad/s = {:.0} rpm", top.0, top.0 * 60.0 / std::f32::consts::TAU);

    // 5: the millisecond counter, also across the wrap-around at u32::MAX
    println!("5. elapsed(1000 ms → 1250 ms) = {} ms, across the wrap = {} ms", elapsed(Millis(1000), Millis(1250)).0, elapsed(Millis(u32::MAX - 9), Millis(20)).0);

    // 6: switch on and simulate 300 ms with your euler_step, 0.1 ms per step
    let dt = 1.0e-4;
    let mut s = MotorState { current: Amps(0.0), speed: RadPerSec(0.0) };
    let (mut current, mut speed) = (Vec::new(), Vec::new());
    for step in 0..3000 {
        s = euler_step(&motor, s, Volts(volts), dt);
        if step % 10 == 0 {
            current.push(s.current.0);
            speed.push(s.speed.0);
        }
    }
    println!("6. euler_step × 3000    → after 300 ms: {:.0} rad/s, {:.3} A", s.speed.0, s.current.0);

    boti::chart("Speed after switching on (euler_step)")
        .x_label("time (ms)")
        .y_label("rad/s")
        .x_range(0.0, 300.0)
        .line("speed", &speed)
        .hline(top.0, "steady_state_speed")
        .show();
    boti::chart("Current: a spike at start-up, then it settles")
        .x_label("time (ms)")
        .y_label("A")
        .x_range(0.0, 300.0)
        .line("current", &current)
        .hline(stall.0, "stall_current")
        .show();
}
