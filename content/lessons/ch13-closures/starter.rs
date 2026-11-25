//! Chapter 13.1 — Closures: configurable transfer functions
//! Press Ctrl+Enter to compile and run the tests.

/// TODO 1: a linear block y = gain * x + offset
pub fn make_linear(gain: f32, offset: f32) -> impl Fn(f32) -> f32 {
    todo!();
    |x| x
}

/// TODO 2: a continuous deadband: 0 inside ±half_width, shifted line outside
pub fn make_deadband(half_width: f32) -> impl Fn(f32) -> f32 {
    todo!();
    |x| x
}

/// TODO 3: chain two blocks: f runs first, then g  →  g(f(x))
pub fn compose<F, G>(f: F, g: G) -> impl Fn(f32) -> f32
where
    F: Fn(f32) -> f32,
    G: Fn(f32) -> f32,
{
    todo!();
    |x| x
}

/// TODO 4: piecewise-linear calibration curve from points sorted by x,
/// clamped at both ends, 0.0 for an empty table
pub fn make_lookup(points: Vec<(f32, f32)>) -> Box<dyn Fn(f32) -> f32> {
    todo!()
}

/// TODO 5: call f on every sample, in order, and collect the results
pub fn apply_all<F: FnMut(f32) -> f32>(samples: &[f32], f: F) -> Vec<f32> {
    todo!()
}

/// TODO 6: frame sequence numbers: start, start+1, … wrapping at u32::MAX
pub fn make_frame_counter(start: u32) -> impl FnMut() -> u32 {
    todo!();
    || 0
}
