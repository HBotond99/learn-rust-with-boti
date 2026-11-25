//! Chapter 21 — Final project: vision-guided gimbal
//! Press Ctrl+Enter to compile and run the tests.
//!
//! camera frame → centroid tracker → PID (per axis) → servo (saturation + slew) → new view

use std::sync::{Arc, Mutex, mpsc};
use std::thread;

/// An 8-bit grayscale camera frame, row-major. (Done for you.)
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

/// TODO 1: weighted centroid of all pixels brighter than `threshold`.
/// Weight of a pixel = (pixel − threshold). None if no pixel is > threshold.
pub fn centroid(frame: &Frame, threshold: u8) -> Option<(f32, f32)> {
    todo!()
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
    /// TODO 2: integral 0, no previous error
    pub fn new(kp: f32, ki: f32, kd: f32, limit: f32) -> Pid {
        todo!()
    }

    /// TODO 2: kp·e + ki·∫e·dt + kd·de/dt, clamped to ±limit.
    /// Anti-windup: clamp the integral to ±limit/|ki| (when ki != 0).
    /// First call (no previous error): derivative = 0.
    pub fn update(&mut self, error: f32, dt: f32) -> f32 {
        todo!()
    }

    /// TODO 2: forget the integral and the previous error
    pub fn reset(&mut self) {
        todo!()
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
    /// TODO 3: start at 0° (clamped into min..=max)
    pub fn new(min: f32, max: f32, max_rate: f32) -> Servo {
        todo!()
    }

    /// TODO 3: clamp target to min..=max, then move toward it by at most
    /// max_rate·dt degrees. Return the new angle.
    pub fn move_toward(&mut self, target: f32, dt: f32) -> f32 {
        todo!()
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
    /// TODO 4: one control cycle. Track the target; None (and no movement)
    /// if it isn't found. Otherwise compute the pixel error (ex, ey) =
    /// centroid − frame.center(), feed it (in degrees) to the PIDs, move each
    /// servo toward angle + correction, and return Some((ex, ey)).
    /// Signs: target right (ex > 0) → pan +; target above (ey < 0) → tilt +.
    pub fn step(&mut self, frame: &Frame, dt: f32) -> Option<(f32, f32)> {
        todo!()
    }
}

/// TODO 5: run `centroid` on every frame using a pool of `workers` threads
/// (a job channel shared through Arc<Mutex<Receiver>>, like the book's
/// ThreadPool). Results in the original frame order.
pub fn process_parallel(frames: Vec<Frame>, workers: usize, threshold: u8) -> Vec<Option<(f32, f32)>> {
    todo!()
}
