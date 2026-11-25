//! Chapter 21 — Final project: vision-guided gimbal (reference solution)

use std::sync::{Arc, Mutex, mpsc};
use std::thread;

/// An 8-bit grayscale camera frame, row-major.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

impl Frame {
    pub fn new(width: usize, height: usize) -> Frame {
        Frame { width, height, pixels: vec![0; width * height] }
    }

    pub fn get(&self, x: usize, y: usize) -> u8 {
        self.pixels[y * self.width + x]
    }

    /// Optical center in pixel coordinates.
    pub fn center(&self) -> (f32, f32) {
        ((self.width as f32 - 1.0) / 2.0, (self.height as f32 - 1.0) / 2.0)
    }
}

pub fn centroid(frame: &Frame, threshold: u8) -> Option<(f32, f32)> {
    let (mut sum_w, mut sum_x, mut sum_y) = (0.0f32, 0.0f32, 0.0f32);
    for (i, &p) in frame.pixels.iter().enumerate() {
        if p > threshold {
            let w = (p - threshold) as f32;
            let (x, y) = (i % frame.width, i / frame.width);
            sum_w += w;
            sum_x += w * x as f32;
            sum_y += w * y as f32;
        }
    }
    if sum_w == 0.0 { None } else { Some((sum_x / sum_w, sum_y / sum_w)) }
}

#[derive(Debug, Clone)]
pub struct Pid {
    pub kp: f32,
    pub ki: f32,
    pub kd: f32,
    pub limit: f32,
    pub integral: f32,
    pub prev_error: Option<f32>,
}

impl Pid {
    pub fn new(kp: f32, ki: f32, kd: f32, limit: f32) -> Pid {
        Pid { kp, ki, kd, limit, integral: 0.0, prev_error: None }
    }

    pub fn update(&mut self, error: f32, dt: f32) -> f32 {
        self.integral += error * dt;
        if self.ki != 0.0 {
            let max_i = self.limit / self.ki.abs();
            self.integral = self.integral.clamp(-max_i, max_i);
        }
        let derivative = match self.prev_error {
            Some(prev) if dt > 0.0 => (error - prev) / dt,
            _ => 0.0,
        };
        self.prev_error = Some(error);
        let out = self.kp * error + self.ki * self.integral + self.kd * derivative;
        out.clamp(-self.limit, self.limit)
    }

    pub fn reset(&mut self) {
        self.integral = 0.0;
        self.prev_error = None;
    }
}

#[derive(Debug, Clone)]
pub struct Servo {
    pub angle: f32,
    pub min: f32,
    pub max: f32,
    pub max_rate: f32,
}

impl Servo {
    pub fn new(min: f32, max: f32, max_rate: f32) -> Servo {
        Servo { angle: 0.0f32.clamp(min, max), min, max, max_rate }
    }

    pub fn move_toward(&mut self, target: f32, dt: f32) -> f32 {
        let target = target.clamp(self.min, self.max);
        let max_step = self.max_rate * dt;
        self.angle += (target - self.angle).clamp(-max_step, max_step);
        self.angle
    }
}

#[derive(Debug, Clone)]
pub struct Gimbal {
    pub pan: Servo,
    pub tilt: Servo,
    pub pan_pid: Pid,
    pub tilt_pid: Pid,
    pub deg_per_px: f32,
    pub threshold: u8,
}

impl Gimbal {
    pub fn step(&mut self, frame: &Frame, dt: f32) -> Option<(f32, f32)> {
        let (cx, cy) = centroid(frame, self.threshold)?;
        let (x0, y0) = frame.center();
        let (ex, ey) = (cx - x0, cy - y0);
        // right of center → pan right (+); above center (ey < 0) → tilt up (+)
        let pan_corr = self.pan_pid.update(ex * self.deg_per_px, dt);
        let tilt_corr = self.tilt_pid.update(-ey * self.deg_per_px, dt);
        let pan_target = self.pan.angle + pan_corr;
        let tilt_target = self.tilt.angle + tilt_corr;
        self.pan.move_toward(pan_target, dt);
        self.tilt.move_toward(tilt_target, dt);
        Some((ex, ey))
    }
}

pub fn process_parallel(frames: Vec<Frame>, workers: usize, threshold: u8) -> Vec<Option<(f32, f32)>> {
    assert!(workers > 0, "need at least one worker");
    let n = frames.len();
    let (job_tx, job_rx) = mpsc::channel::<(usize, Frame)>();
    let job_rx = Arc::new(Mutex::new(job_rx));
    let (res_tx, res_rx) = mpsc::channel();

    let handles: Vec<_> = (0..workers)
        .map(|_| {
            let rx = Arc::clone(&job_rx);
            let tx = res_tx.clone();
            thread::spawn(move || {
                loop {
                    // the lock guard is dropped at the end of this statement
                    let job = rx.lock().unwrap().recv();
                    match job {
                        Ok((i, frame)) => tx.send((i, centroid(&frame, threshold))).unwrap(),
                        Err(_) => break, // channel closed: graceful shutdown
                    }
                }
            })
        })
        .collect();
    drop(res_tx);

    for job in frames.into_iter().enumerate() {
        job_tx.send(job).unwrap();
    }
    drop(job_tx);

    let mut results = vec![None; n];
    for (i, c) in res_rx {
        results[i] = c;
    }
    for h in handles {
        h.join().unwrap();
    }
    results
}
