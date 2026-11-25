pub fn make_linear(gain: f32, offset: f32) -> impl Fn(f32) -> f32 {
    move |x| gain * x + offset
}

pub fn make_deadband(half_width: f32) -> impl Fn(f32) -> f32 {
    move |x| {
        if x > half_width {
            x - half_width
        } else if x < -half_width {
            x + half_width
        } else {
            0.0
        }
    }
}

pub fn compose<F, G>(f: F, g: G) -> impl Fn(f32) -> f32
where
    F: Fn(f32) -> f32,
    G: Fn(f32) -> f32,
{
    move |x| g(f(x))
}

pub fn make_lookup(points: Vec<(f32, f32)>) -> Box<dyn Fn(f32) -> f32> {
    Box::new(move |x| {
        let Some(&(x0, y0)) = points.first() else {
            return 0.0;
        };
        if x <= x0 {
            return y0;
        }
        for w in points.windows(2) {
            let ((xa, ya), (xb, yb)) = (w[0], w[1]);
            if x <= xb {
                return ya + (yb - ya) * (x - xa) / (xb - xa);
            }
        }
        points[points.len() - 1].1
    })
}

pub fn apply_all<F: FnMut(f32) -> f32>(samples: &[f32], mut f: F) -> Vec<f32> {
    let mut out = Vec::with_capacity(samples.len());
    for &s in samples {
        out.push(f(s));
    }
    out
}

pub fn make_frame_counter(start: u32) -> impl FnMut() -> u32 {
    let mut next = start;
    move || {
        let n = next;
        next = next.wrapping_add(1);
        n
    }
}
