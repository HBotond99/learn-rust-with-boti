# Task: closed-loop visual tracking

The tests simulate a 48 × 36 camera (0.5 °/px) looking at a bright marker, at 50 frames per second (`dt = 0.02 s`). After each `Gimbal::step`, they render the next frame from the new servo angles. `Frame` is already written for you.

## 1 · `centroid(frame: &Frame, threshold: u8) -> Option<(f32, f32)>`
Weighted centroid `(x, y)` of all pixels **strictly brighter** than `threshold`, with weight `pixel − threshold`. Pixel `i` is at `x = i % width`, `y = i / width`. If no pixel is above the threshold, return `None`.

## 2 · `Pid`
- `new(kp, ki, kd, limit)`: `integral = 0`, `prev_error = None`.
- `update(error, dt)`:
  1. `integral += error * dt`; if `ki != 0`, clamp `integral` to `±limit / |ki|` (anti-windup).
  2. derivative = `(error − prev) / dt`, or `0` when there is no previous error. Then store `error` as `prev_error`.
  3. return `kp·error + ki·integral + kd·derivative`, clamped to `±limit`.
- `reset()`: integral back to 0 and `prev_error = None`.

## 3 · `Servo`
- `new(min, max, max_rate)`: angle starts at `0.0` (clamped into `min..=max`).
- `move_toward(target, dt)`: clamp `target` to `min..=max`, then move `angle` toward it by **at most** `max_rate · dt` degrees (no overshoot). Return the new angle.

## 4 · `Gimbal::step(&mut self, frame, dt) -> Option<(f32, f32)>`
1. Find the centroid with `self.threshold`. If there is none, return `None` **without** touching the PIDs or servos.
2. Pixel error `(ex, ey) = centroid − frame.center()`.
3. `pan_pid.update(ex · deg_per_px, dt)` and `tilt_pid.update(−ey · deg_per_px, dt)` give angle corrections (image y points down, tilt up is +).
4. Move each servo toward `current angle + correction`.
5. Return `Some((ex, ey))`.

## 5 · `process_parallel(frames, workers, threshold) -> Vec<Option<(f32, f32)>>`
Run `centroid` on every frame with a pool of `workers` threads (`workers ≥ 1`), like the book's `ThreadPool`. The result vector has one entry per frame, **in the original order**. Shut down cleanly: drop the job sender and `join` every worker.

```hint
Centroid with one pass and three accumulators:

    for (i, &p) in frame.pixels.iter().enumerate() {
        if p > threshold {
            let w = (p - threshold) as f32;
            sum_w += w;
            sum_x += w * (i % frame.width) as f32;
            sum_y += w * (i / frame.width) as f32;
        }
    }
```

```hint
The `?` operator works on `Option` too: `let (cx, cy) = centroid(frame, self.threshold)?;` returns `None` from `step` right away when the target is lost.
```

```hint
`self.pan.move_toward(self.pan.angle + pan_corr, dt)` compiles: the argument (an `f32`, which is `Copy`) is evaluated before the mutable borrow of `self.pan` becomes active. If the error plot grows instead of shrinking, or the gimbal hits an end stop, one of your signs is flipped.
```

```hint
Worker pool skeleton: `let (job_tx, job_rx) = mpsc::channel::<(usize, Frame)>();`, wrap `job_rx` in `Arc<Mutex<…>>`, and give every worker a clone of the `Arc` and of a results `Sender`. In the worker, write `let job = rx.lock().unwrap().recv();` as its **own statement**, so the lock is released before the work starts (`while let Ok(job) = rx.lock().unwrap().recv()` would hold the lock while processing). Send `(index, result)` back, then fill `vec![None; n]` by index.
```
