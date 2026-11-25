/// Discrete PID controller with output clamping and anti-windup.
#[derive(Debug, Clone)]
pub struct Pid {
    kp: f32,
    ki: f32,
    kd: f32,
    dt: f32,
    integral: f32,
    prev_error: f32,
    first: bool,
    out_min: f32,
    out_max: f32,
}

impl Pid {
    pub fn new(kp: f32, ki: f32, kd: f32, dt: f32) -> Self {
        Self {
            kp,
            ki,
            kd,
            dt,
            integral: 0.0,
            prev_error: 0.0,
            first: true,
            out_min: f32::NEG_INFINITY,
            out_max: f32::INFINITY,
        }
    }

    pub fn with_limits(self, out_min: f32, out_max: f32) -> Self {
        Self { out_min, out_max, ..self }
    }
}

impl Pid {
    pub fn update(&mut self, setpoint: f32, measured: f32) -> f32 {
        let e = setpoint - measured;
        let p = self.kp * e;
        let d = if self.first {
            0.0
        } else {
            self.kd * (e - self.prev_error) / self.dt
        };
        let new_integral = self.integral + e * self.dt;
        let u = p + self.ki * new_integral + d;
        let pushing_up = u > self.out_max && e > 0.0;
        let pushing_down = u < self.out_min && e < 0.0;
        if !(pushing_up || pushing_down) {
            self.integral = new_integral;
        }
        self.prev_error = e;
        self.first = false;
        u.clamp(self.out_min, self.out_max)
    }

    pub fn integral(&self) -> f32 {
        self.integral
    }

    pub fn reset(&mut self) {
        self.integral = 0.0;
        self.prev_error = 0.0;
        self.first = true;
    }
}
