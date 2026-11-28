// ▶ Run (F5) starts here. This example main() points a simulated camera gimbal at a bright marker with your code.
// Move the sliders under the Run output to retune the PIDs, move the marker or change the threshold: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };
    let close = |a: f32, b: f32| (a - b).abs() < 0.01;

    // A tiny 48 × 36 camera, 0.5 °/px. The marker is a bright blob at world angles (az, el) on a dim
    // background (20); render() draws what the camera sees when the gimbal points at (pan, tilt).
    let (w, h, deg_per_px, dt) = (48usize, 36usize, 0.5f32, 0.02f32);
    let render = |az: f32, el: f32, pan: f32, tilt: f32| {
        let mut f = Frame::new(w, h);
        let (tx, ty) = (23.5 + (az - pan) / deg_per_px, 17.5 - (el - tilt) / deg_per_px);
        for (i, p) in f.pixels.iter_mut().enumerate() {
            let (dx, dy) = ((i % w) as f32 - tx, (i / w) as f32 - ty);
            *p = (20.0 + 200.0 * (-(dx * dx + dy * dy) / 5.0).exp()) as u8;
        }
        f
    };

    // 1: the marker at (6°, −3°) seen from (0°, 0°) sits 12 px right and 6 px below the centre (23.5, 17.5)
    let c = centroid(&render(6.0, -3.0, 0.0, 0.0), 60);
    println!("1. centroid of the first frame → {c:.2?}  {}", mark(c.is_some_and(|(x, y)| close(x, 35.5) && close(y, 23.5)), "Some((35.50, 23.50))"));
    println!("   centroid of a black frame → {:?}  {}", centroid(&Frame::new(w, h), 60), mark(centroid(&Frame::new(w, h), 60).is_none(), "None"));

    // 2: the PID on its own (kp 0.35, ki 2, limit 5°), the same error twice
    let mut pid = Pid::new(0.35, 2.0, 0.0, 5.0);
    let (a, b) = (pid.update(4.0, dt), pid.update(4.0, dt));
    println!("2. update(4°) twice → {a:.3}, {b:.3}  {}", mark(close(a, 1.56) && close(b, 1.72), "1.560, 1.720 (the integral grows)"));
    let big = Pid::new(10.0, 0.0, 0.0, 5.0).update(4.0, dt);
    println!("   kp 10 × 4° = 40, clamped → {big}  {}", mark(close(big, 5.0), "5 (the ±limit)"));
    pid.reset();
    println!("   after reset(): integral {}, prev_error {:?}  {}", pid.integral, pid.prev_error, mark(pid.integral == 0.0 && pid.prev_error.is_none(), "0 and None"));

    // 3: a servo that turns at most 180 °/s, so 3.6° per 20 ms frame
    let mut servo = Servo::new(-90.0, 90.0, 180.0);
    let (s1, s2, s3) = (servo.move_toward(10.0, dt), servo.move_toward(4.0, dt), servo.move_toward(200.0, 1.0));
    println!("3. toward 10° → {s1:.1}°, toward 4° → {s2:.1}°, toward 200° for 1 s → {s3:.1}°  {}",
        mark(close(s1, 3.6) && close(s2, 4.0) && close(s3, 90.0), "3.6, 4.0 (no overshoot), 90.0 (end stop)"));

    // 4: close the loop for 2 s at 50 fps, with the settings from the sliders
    let kp = boti::slider("kp", 0.35, 0.0, 1.5) as f32;
    let ki = boti::slider("ki", 2.0, 0.0, 10.0) as f32;
    let az = boti::slider("marker azimuth (°)", 6.0, -11.0, 11.0) as f32;
    let el = boti::slider("marker elevation (°)", -3.0, -8.0, 8.0) as f32;
    let threshold = boti::slider("threshold", 60.0, 0.0, 200.0) as u8;
    let mut g = Gimbal {
        pan: Servo::new(-90.0, 90.0, 180.0),
        tilt: Servo::new(-30.0, 60.0, 180.0),
        pan_pid: Pid::new(kp, ki, 0.0, 5.0),
        tilt_pid: Pid::new(kp, ki, 0.0, 5.0),
        deg_per_px,
        threshold,
    };
    let lost = g.clone().step(&Frame::new(w, h), dt);
    println!("4. step() on a black frame → {lost:?}  {}", mark(lost.is_none(), "None (target lost: don't move)"));
    let (mut frames, mut ex, mut ey, mut pan, mut tilt, mut misses) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), 0);
    for _ in 0..100 {
        let frame = render(az, el, g.pan.angle, g.tilt.angle);
        match g.step(&frame, dt) {
            Some((x, y)) => { ex.push(x); ey.push(y); }
            None => { misses += 1; ex.push(*ex.last().unwrap_or(&0.0)); ey.push(*ey.last().unwrap_or(&0.0)); }
        }
        pan.push(g.pan.angle);
        tilt.push(g.tilt.angle);
        frames.push(frame);
    }
    let (fx, fy) = (ex[99], ey[99]);
    let locked = fx.abs() < 0.5 && fy.abs() < 0.5;
    println!("   after 2 s: error ({fx:.2}, {fy:.2}) px, pan {:.2}°, tilt {:.2}° (marker at {az:.1}°, {el:.1}°) → {}",
        pan[99], tilt[99], if locked { "locked on" } else { "not centred yet" });
    if misses > 0 {
        println!("   the marker was not found in {misses} frames (threshold too high?)");
    }
    boti::chart("Pixel error: should shrink to 0").x_label("time (ms)").y_label("px").x_range(20.0, 2000.0)
        .line("ex (right +)", &ex).line("ey (down +)", &ey).hline(0.0, "centred").show();
    boti::chart("Servo angles chase the marker").x_label("time (ms)").y_label("°").x_range(20.0, 2000.0)
        .line("pan", &pan).line("tilt", &tilt).hline(az, "marker az").hline(el, "marker el").show();
    boti::images("What the camera sees").image("first frame", w, h, &frames[0].pixels).image("last frame", w, h, &frames[99].pixels).show();

    // 5: re-check every frame on 4 worker threads; the answers must come back in frame order
    let one_by_one: Vec<_> = frames.iter().map(|f| centroid(f, threshold)).collect();
    let parallel = process_parallel(frames, 4, threshold);
    println!("5. process_parallel(100 frames, 4 workers) → {} results  {}", parallel.len(),
        mark(parallel == one_by_one, "the same 100 centroids as one-by-one, in order"));
}
