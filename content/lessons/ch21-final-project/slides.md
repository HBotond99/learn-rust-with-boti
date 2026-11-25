# The capstone: a vision-guided gimbal

The Rust book ends with a multithreaded web server. Here you build the embedded counterpart: a **pan/tilt gimbal that keeps a bright target in the center of the camera image**.

```visual
{ "type": "controlloop", "title": "Visual servoing loop (once per frame, 50 Hz)", "setpoint": "image center", "controller": "PID × 2 (pan, tilt)", "plant": "servos + gimbal", "sensor": "camera + centroid tracker" }
```

1. **Camera**: a 48 × 36 grayscale frame (simulated by the tests).
2. **Tracker**: threshold + weighted centroid gives the target's pixel position.
3. **Controller**: one PID per axis turns the pixel error into an angle correction.
4. **Actuator**: each servo has end stops (saturation) and a maximum speed (slew rate).
5. **Plant**: moving the gimbal shifts what the camera sees. The loop is closed.

```book
[21. Final Project: Building a Multithreaded Web Server](https://doc.rust-lang.org/book/ch21-00-final-project-a-web-server.html)
```

---

# What each chapter contributes

| chapter | used here |
|---|---|
| 3 control flow | the control loop, `if`-based clamping |
| 4 ownership, slices | `&Frame` borrowed by the tracker, moved into worker threads |
| 5 structs, `impl` | `Pid`, `Servo`, `Gimbal` with state and methods |
| 6 `Option` | `centroid` returns `None` when the target is lost; `?` in `step` |
| 8 `Vec` | pixel buffers, result vectors |
| 10 traits, generics | `#[derive]`, `Clone`; the same PID works for any axis |
| 11 tests | the hidden tests are a hardware-in-the-loop simulation |
| 13 iterators, closures | `enumerate`, `map`, `fold` over pixels |
| 16 threads, channels | the frame-processing worker pool |
| 20 unsafe, registers | on hardware: the LEDC PWM registers that drive the servos |

```why
Real firmware is never one concept. It is a pipeline of small, testable pieces with clear types between them: `Frame → Option<(f32, f32)> → f32 → angle`. Each piece in this task is a pure function or a small struct, so each one can be tested alone and then together in the closed loop.
```

---

# Tracker: threshold + weighted centroid

```visual
{"type":"images","title":"Threshold, then weighted centroid","images":[{"label":"camera frame","width":16,"height":12,"pixels":[14,30,23,30,9,29,17,10,11,33,34,23,20,22,23,27,27,18,19,28,17,20,11,27,33,26,26,44,19,23,20,11,11,23,27,10,23,30,15,27,32,48,67,70,45,25,33,24,17,32,20,12,14,30,25,32,49,96,123,114,94,57,21,23,26,29,17,18,23,28,24,39,86,155,192,199,123,63,45,28,13,9,15,28,26,14,25,47,82,150,207,196,148,65,40,28,19,14,21,16,10,18,22,41,75,125,153,158,109,48,37,30,22,28,9,26,18,32,31,20,38,77,96,98,74,28,35,15,32,14,30,28,24,22,17,15,16,24,34,49,25,23,22,32,13,21,20,18,21,9,24,14,20,16,31,31,22,12,30,10,22,12,28,17,23,19,14,16,25,16,9,28,22,23,26,21,15,13,31,27,9,16,20,9,21,30,18,30,8,32,14,18]},{"label":"weights (p − 80), scaled","width":16,"height":12,"pixels":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,32,86,68,28,0,0,0,0,0,0,0,0,0,0,0,12,150,224,238,86,0,0,0,0,0,0,0,0,0,0,0,4,140,254,232,136,0,0,0,0,0,0,0,0,0,0,0,0,90,146,156,58,0,0,0,0,0,0,0,0,0,0,0,0,0,32,36,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}]}
```

`cx = Σ wᵢ·xᵢ / Σ wᵢ`, `cy = Σ wᵢ·yᵢ / Σ wᵢ`, with weight `wᵢ = pᵢ − T` for pixels brighter than the threshold `T` (others count 0).

- Thresholding at `T` removes the background noise completely.
- Weighting by `p − T` (not just "bright or not") gives **sub-pixel** accuracy: the edge pixels of the blob pull the centroid by how bright they are.
- No pixel above `T` → `None`. The controller must then **hold**, not chase noise.

```eng
The same algorithm finds the laser spot in a triangulation sensor, the pupil in an eye tracker, and a fluorescent bead in a microscope image. It's the first moment of the intensity distribution, the "center of mass" of the light.
```

---

# PID per axis, with anti-windup

```rust
pub fn update(&mut self, error: f32, dt: f32) -> f32 {
    self.integral += error * dt;
    let max_i = self.limit / self.ki.abs();             // anti-windup clamp
    self.integral = self.integral.clamp(-max_i, max_i);
    let d = match self.prev_error {                     // no derivative kick
        Some(prev) => (error - prev) / dt,
        None => 0.0,
    };
    self.prev_error = Some(error);
    (self.kp * error + self.ki * self.integral + self.kd * d).clamp(-self.limit, self.limit)
}
```

- The error is converted from pixels to **degrees** first: `error_deg = error_px × deg_per_px` (24° field of view / 48 px = 0.5 °/px). Then the gains have physical units.
- **Windup:** while the servo is saturated, the integral keeps growing and later causes a big overshoot. Clamping the integral prevents it.
- **Derivative kick:** on the first sample there is no previous error, so the derivative is 0 instead of a huge spike.

---

# Servos: saturation and slew rate

```rust
pub fn move_toward(&mut self, target: f32, dt: f32) -> f32 {
    let target = target.clamp(self.min, self.max);    // mechanical end stops
    let step = self.max_rate * dt;                    // e.g. 180 °/s × 20 ms = 3.6°
    self.angle += (target - self.angle).clamp(-step, step);
    self.angle
}
```

A hobby servo gets a **50 Hz PWM** signal with a 1–2 ms pulse (often 0.5–2.5 ms for the full range); the pulse width sets the angle. Its datasheet speed, for example *0.12 s / 60°* (≈ 500 °/s), is the slew limit. On the ESP32-C3 the **LEDC** peripheral generates this PWM: with a 14-bit duty resolution at 50 Hz, one count is about 1.2 µs.

```eng
Modelling actuator limits in the simulation is what makes a controller survive real hardware. A PID tuned on a perfect, infinitely fast plant overshoots or oscillates once the motor can't keep up.
```

---

# Closing the loop: signs and geometry

```rust
let (cx, cy) = centroid(frame, self.threshold)?;      // lost → return None, hold
let (x0, y0) = frame.center();                        // (23.5, 17.5) for 48 × 36
let (ex, ey) = (cx - x0, cy - y0);
let pan_corr  = self.pan_pid.update( ex * self.deg_per_px, dt);
let tilt_corr = self.tilt_pid.update(-ey * self.deg_per_px, dt);  // image y points down!
self.pan.move_toward(self.pan.angle + pan_corr, dt);
```

- **Target right of center → pan right.** Image `y` grows *downward*, elevation grows *upward*, so tilt needs a minus sign. Get one sign wrong and the loop runs away (positive feedback).
- The PID output is an **angle correction** added to the current angle, so the gimbal itself acts as an integrator. The PID's own `I` term then removes the lag when tracking a moving target.

The test plots the pixel error over 6 s of a moving target, and shows camera frames with a crosshair.

---

# The book's web server, and the same idea for frames

The book builds an HTTP server in three steps: single-threaded, then a **`ThreadPool`**, then **graceful shutdown**.

```rust
type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker { id: usize, thread: thread::JoinHandle<()> }
// all workers share one receiver:  Arc<Mutex<mpsc::Receiver<Job>>>
loop {
    let job = receiver.lock().unwrap().recv();   // guard dropped at the `;`
    match job {
        Ok(job) => job(),
        Err(_) => break,                          // sender dropped → shut down
    }
}
// impl Drop for ThreadPool: drop the sender, then join every worker
```

`process_parallel` is the same design with frames as jobs: a fixed number of workers, one shared job queue, a results channel, and shutdown by **dropping the sender**. Since results arrive in any order, each job carries its frame index.

```book
[21.2 Multithreaded server](https://doc.rust-lang.org/book/ch21-02-multithreaded.html) · [21.3 Graceful shutdown](https://doc.rust-lang.org/book/ch21-03-graceful-shutdown-and-cleanup.html)
```

---

# On the real ESP32-C3

- **No camera interface.** The C3 has no parallel camera port (the ESP32-S3 has one). Options: a low-resolution I²C thermal array (e.g. MLX90640, 32 × 24 pixels: hand or heat-source tracking), or a smart camera (OpenMV, an ESP32-S3 board) that sends centroids over UART.
- **One core, no OS threads.** Replace the thread pool with Embassy **tasks** and `embassy_sync::channel::Channel`: one task reads frames, one tracks, one runs the PID at a fixed rate.
- **No FPU.** `f32` math is emulated in software. At 48 × 36 pixels it's fine; for bigger frames, compute the centroid with integer sums (`u32` accumulators) and only divide once.
- **RAM:** a 48 × 36 frame is 1.7 KB; QVGA (320 × 240) is 77 KB of the 400 KB.
- **Servos:** two LEDC channels at 50 Hz. The register-level access from chapter 20 is what the HAL does underneath.

---

# Recap

- Pipeline: **frame → centroid → pixel error → PID (deg) → servo (clamp + slew) → new frame**.
- Weighted centroid above a threshold: sub-pixel, robust to background noise; `None` when lost.
- PID with integral clamp (anti-windup) and no derivative kick; output saturated.
- Signs matter: image `y` points down. A wrong sign turns negative feedback into positive feedback.
- The book's `ThreadPool`: shared `Arc<Mutex<Receiver>>`, shutdown by dropping the sender and joining.

**Task:** implement the centroid tracker, the PID, the servo model and one gimbal control step, then process frames on a worker pool. The tests close the loop with a simulated camera and plot your tracking error.
