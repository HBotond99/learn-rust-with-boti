pub const TIMER_FREQ_HZ: u32 = 16_000_000;
pub const TICKS_PER_MS: u32 = TIMER_FREQ_HZ / 1_000;

pub fn integrate_steps(steps: u32, step_um: u32) -> u32 {
    let mut position = 0;
    for _ in 0..steps {
        position = position + step_um;
    }
    position
}

pub fn ticks_to_ms(ticks: u32) -> u32 {
    ticks / TICKS_PER_MS
}

pub fn sensor_to_celsius(raw: i32) -> i32 {
    let t = raw;
    let t = t - 500;
    let t = t / 100;
    t
}
