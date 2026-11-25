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

/// Deterministic pseudo-random noise in [-0.5, 0.5)
struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32 - 0.5
    }
}

const W: usize = 48;
const H: usize = 36;
const DEG_PER_PX: f32 = 0.5; // 24° × 18° field of view
const DT: f32 = 0.02; // 50 frames per second
const THRESHOLD: u8 = 80;

/// Synthetic camera: dark noisy background + a bright Gaussian target (an IR LED
/// marker) centred at pixel (tx, ty). Parts outside the frame are simply cut off.
fn render(tx: f32, ty: f32, rng: &mut Lcg) -> Frame {
    let mut f = Frame::new(W, H);
    for y in 0..H {
        for x in 0..W {
            let (dx, dy) = (x as f32 - tx, y as f32 - ty);
            let blob = 200.0 * (-(dx * dx + dy * dy) / (2.0 * 1.6 * 1.6)).exp();
            let v = 20.0 + 24.0 * rng.next() + blob;
            f.pixels[y * W + x] = v.clamp(0.0, 255.0) as u8;
        }
    }
    f
}

/// Camera model: where does a target at world angles (az, el) appear when the
/// gimbal points at (pan, tilt)? Image y grows downward, elevation grows upward.
fn project(az: f32, el: f32, pan: f32, tilt: f32) -> (f32, f32) {
    let (x0, y0) = ((W as f32 - 1.0) / 2.0, (H as f32 - 1.0) / 2.0);
    (x0 + (az - pan) / DEG_PER_PX, y0 - (el - tilt) / DEG_PER_PX)
}

fn gimbal() -> Gimbal {
    Gimbal {
        pan: Servo::new(-90.0, 90.0, 180.0),
        tilt: Servo::new(-30.0, 60.0, 180.0),
        pan_pid: Pid::new(0.35, 2.0, 0.0, 5.0),
        tilt_pid: Pid::new(0.35, 2.0, 0.0, 5.0),
        deg_per_px: DEG_PER_PX,
        threshold: THRESHOLD,
    }
}

/// Copy of a frame with a dim crosshair through the optical center, for display.
fn with_crosshair(f: &Frame) -> Vec<u8> {
    let mut p = f.pixels.clone();
    for x in 0..W {
        for y in [H / 2 - 1, H / 2] {
            if p[y * W + x] < 90 {
                p[y * W + x] = 90;
            }
        }
    }
    for y in 0..H {
        for x in [W / 2 - 1, W / 2] {
            if p[y * W + x] < 90 {
                p[y * W + x] = 90;
            }
        }
    }
    p
}

#[test]
fn tracker_finds_a_symmetric_blob_exactly() {
    let mut f = Frame::new(W, H);
    // a 3×3 plus-shaped marker centred on (10, 7)
    for (x, y, v) in [(10, 7, 250u8), (9, 7, 180), (11, 7, 180), (10, 6, 180), (10, 8, 180)] {
        f.pixels[y * W + x] = v;
    }
    let c = centroid(&f, THRESHOLD).expect("a bright marker must be found");
    assert!((c.0 - 10.0).abs() < 1e-4 && (c.1 - 7.0).abs() < 1e-4, "symmetric marker at (10, 7), got {c:?}");
}

#[test]
fn tracker_is_subpixel_accurate_on_noisy_frames() {
    let mut rng = Lcg(3);
    for &(tx, ty) in &[(25.3f32, 18.6f32), (5.5, 30.25), (40.8, 4.1)] {
        let f = render(tx, ty, &mut rng);
        let (cx, cy) = centroid(&f, THRESHOLD).expect("target in view must be found");
        assert!(
            (cx - tx).abs() < 0.25 && (cy - ty).abs() < 0.25,
            "target at ({tx}, {ty}), your centroid ({cx:.2}, {cy:.2}). Are you weighting by (pixel − threshold)?"
        );
    }
}

#[test]
fn tracker_returns_none_without_a_target() {
    let mut rng = Lcg(11);
    let dark = render(-100.0, -100.0, &mut rng); // target far outside the frame
    assert_eq!(centroid(&dark, THRESHOLD), None, "only background noise (≤ 32) below threshold 80 → None");
    assert_eq!(centroid(&Frame::new(4, 4), 0), None, "an all-zero frame has no pixel > 0 → None");
}

#[test]
fn pid_proportional_derivative_and_saturation() {
    let mut p = Pid::new(1.5, 0.0, 0.0, 10.0);
    assert!((p.update(2.0, 0.01) - 3.0).abs() < 1e-5, "P only: 1.5 × 2.0 = 3.0");
    assert_eq!(p.update(100.0, 0.01), 10.0, "output saturates at +limit");
    assert_eq!(p.update(-100.0, 0.01), -10.0, "output saturates at −limit");

    let mut d = Pid::new(0.0, 0.0, 1.0, 100.0);
    assert_eq!(d.update(1.0, 0.5), 0.0, "first update: no previous error → no derivative kick");
    assert!((d.update(2.0, 0.5) - 2.0).abs() < 1e-5, "D: (2.0 − 1.0) / 0.5 = 2.0");
    d.reset();
    assert_eq!(d.update(5.0, 0.5), 0.0, "after reset() the derivative starts fresh");
}

#[test]
fn pid_integral_with_anti_windup() {
    let mut i = Pid::new(0.0, 1.0, 0.0, 2.0);
    let mut out = 0.0;
    for _ in 0..10 {
        out = i.update(1.0, 0.1);
    }
    assert!((out - 1.0).abs() < 1e-4, "I: ki × Σ e·dt = 1 × 10 × 0.1 = 1.0, got {out}");
    for _ in 0..100 {
        out = i.update(10.0, 0.1);
    }
    assert_eq!(out, 2.0, "large error for a long time → output at the limit");
    let back = i.update(-1.0, 0.1);
    assert!(
        (back - 1.9).abs() < 1e-4,
        "anti-windup: the integral term was capped at the limit (2.0), so one step of −1 × 0.1 gives 1.9, got {back}"
    );
}

#[test]
fn servo_saturates_and_limits_slew_rate() {
    let mut s = Servo::new(-90.0, 90.0, 60.0);
    assert_eq!(s.angle, 0.0, "a new servo starts at 0°");
    assert!((s.move_toward(30.0, 0.1) - 6.0).abs() < 1e-5, "60 °/s × 0.1 s = at most 6° per step");
    for _ in 0..10 {
        s.move_toward(30.0, 0.1);
    }
    assert!((s.angle - 30.0).abs() < 1e-5, "reaches the target and stops without overshoot, got {}", s.angle);
    let mut fast = Servo::new(-90.0, 90.0, 10_000.0);
    assert_eq!(fast.move_toward(200.0, 1.0), 90.0, "targets beyond the mechanical end stop are clamped");
    assert_eq!(fast.move_toward(-500.0, 1.0), -90.0);
}

#[test]
fn gimbal_centers_a_static_target() {
    let mut g = gimbal();
    let mut rng = Lcg(5);
    let (az, el) = (7.0, -4.0); // target is right of and below the boresight
    let lost = Frame::new(W, H);
    assert_eq!(g.step(&lost, DT), None, "no target → None");
    assert_eq!((g.pan.angle, g.tilt.angle), (0.0, 0.0), "no target → servos hold still");

    let mut err = (0.0, 0.0);
    for _ in 0..150 {
        let (tx, ty) = project(az, el, g.pan.angle, g.tilt.angle);
        err = g.step(&render(tx, ty, &mut rng), DT).expect("target stays in view");
    }
    assert!(
        (g.pan.angle - az).abs() < 0.3 && (g.tilt.angle - el).abs() < 0.3,
        "after 3 s the gimbal should point at (7°, −4°), got ({:.2}°, {:.2}°). Check the signs: \
         target right → pan +, target above center (smaller y) → tilt +",
        g.pan.angle,
        g.tilt.angle
    );
    assert!(err.0.abs() < 0.6 && err.1.abs() < 0.6, "final pixel error should be < 0.6 px, got {err:?}");
}

#[test]
fn gimbal_tracks_a_moving_target_in_closed_loop() {
    let mut g = gimbal();
    let mut rng = Lcg(2024);
    let (mut ex, mut ey, mut pan, mut az_hist) = (vec![], vec![], vec![], vec![]);
    let mut shots = Vec::new();
    for k in 0..300 {
        let t = k as f32 * DT;
        let az = 8.0 + 6.0 * (0.8 * t).sin();
        let el = -5.0 + 3.0 * (1.1 * t + 0.5).sin();
        let (tx, ty) = project(az, el, g.pan.angle, g.tilt.angle);
        let frame = render(tx, ty, &mut rng);
        let e = g.step(&frame, DT).unwrap_or((f32::NAN, f32::NAN));
        if [0, 8, 25, 299].contains(&k) {
            shots.push((k, with_crosshair(&frame)));
        }
        ex.push(e.0);
        ey.push(e.1);
        pan.push(g.pan.angle);
        az_hist.push(az);
    }
    viz(
        "1_error",
        format!(
            r#"{{"kind":"plot","title":"Closed loop: pixel error of your tracker + PID + servos","xLabel":"frame (20 ms)","yLabel":"px","series":[{{"name":"error x","data":[{}]}},{{"name":"error y","data":[{}]}}],"hlines":[{{"y":0,"label":"center"}}]}}"#,
            join(&ex),
            join(&ey)
        ),
    );
    viz(
        "2_pan",
        format!(
            r#"{{"kind":"plot","title":"Pan axis: target azimuth vs. gimbal angle","xLabel":"frame (20 ms)","yLabel":"deg","series":[{{"name":"target az","data":[{}]}},{{"name":"pan servo","data":[{}]}}]}}"#,
            join(&az_hist),
            join(&pan)
        ),
    );
    let images: Vec<String> = shots
        .iter()
        .map(|(k, px)| {
            format!(
                r#"{{"label":"frame {k}","width":{W},"height":{H},"pixels":[{}]}}"#,
                px.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(",")
            )
        })
        .collect();
    viz(
        "3_frames",
        format!(r#"{{"kind":"images","title":"Camera view (crosshair = optical center)","images":[{}]}}"#, images.join(",")),
    );

    assert!(ex.iter().chain(&ey).all(|e| e.is_finite()), "the target must never be lost");
    let first = (ex[0] * ex[0] + ey[0] * ey[0]).sqrt();
    let tail = 100..300;
    let rms = (tail.clone().map(|k| ex[k] * ex[k] + ey[k] * ey[k]).sum::<f32>() / tail.len() as f32).sqrt();
    assert!(first > 10.0, "sanity: the target starts far from center ({first:.1} px)");
    assert!(rms < 0.5, "after settling, the RMS tracking error should be < 0.5 px, got {rms:.2} px");
}

#[test]
fn worker_pool_matches_sequential_tracking() {
    let mut rng = Lcg(77);
    let frames: Vec<Frame> = (0..24)
        .map(|k| {
            if k % 7 == 3 {
                render(-50.0, -50.0, &mut rng) // occasional frame without target
            } else {
                render(4.0 + 1.5 * k as f32, 30.0 - k as f32, &mut rng)
            }
        })
        .collect();
    let sequential: Vec<_> = frames.iter().map(|f| centroid(f, THRESHOLD)).collect();
    let parallel = process_parallel(frames.clone(), 4, THRESHOLD);
    assert_eq!(parallel.len(), frames.len(), "one result per frame");
    assert_eq!(parallel, sequential, "results must be identical and in the original frame order");
    let single = process_parallel(frames, 1, THRESHOLD);
    assert_eq!(single, sequential, "a pool with one worker works too");
}
