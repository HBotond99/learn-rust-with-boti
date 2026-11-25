pub fn clamp_percent(x: i32) -> u8 {
    let c = if x > 100 {
        100
    } else if x < 0 {
        0
    } else {
        x
    };
    c as u8
}

pub fn heater_command(temp_c: f32, setpoint_c: f32, band_c: f32, heater_on: bool) -> bool {
    if temp_c < setpoint_c - band_c / 2.0 {
        true
    } else if temp_c > setpoint_c + band_c / 2.0 {
        false
    } else {
        heater_on
    }
}

pub fn count_beats(signal: [f32; 300], high: f32, low: f32) -> u32 {
    let mut beats = 0;
    let mut armed = true;
    for s in signal {
        if armed && s > high {
            beats += 1;
            armed = false;
        } else if !armed && s < low {
            armed = true;
        }
    }
    beats
}

pub fn heart_rate_bpm(beats: u32, duration_s: u32) -> u32 {
    if duration_s == 0 {
        return 0;
    }
    beats * 60 / duration_s
}
