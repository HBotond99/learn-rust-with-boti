//! Chapter 3.1 — Variables, mutability & constants
//! Press Ctrl+Enter to compile and run the tests.

// TODO 1: a public constant TIMER_FREQ_HZ (u32) = 16 MHz
//         and TICKS_PER_MS (u32) computed from it.


/// Moves a stepper stage `steps` times by `step_um` micrometres
/// and returns the final position in micrometres.
/// TODO 2: this does not compile — fix it with the smallest change.
pub fn integrate_steps(steps: u32, step_um: u32) -> u32 {
    let position = 0;
    for _ in 0..steps {
        position = position + step_um;
    }
    position
}

/// Converts timer ticks to whole milliseconds.
/// TODO 3: implement using TICKS_PER_MS.
pub fn ticks_to_ms(ticks: u32) -> u32 {
    todo!()
}

/// The sensor reports hundredths of a °C plus a self-heating offset of 500.
/// Example: 2650 -> (2650 - 500) / 100 = 21 °C
/// TODO 4: use shadowing — a new `let t = ...;` for each conversion step.
pub fn sensor_to_celsius(raw: i32) -> i32 {
    let t = raw;
    t
}
