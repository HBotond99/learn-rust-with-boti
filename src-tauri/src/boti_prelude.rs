
// ---- added by Learn Rust with Boti (not part of your code): charts and sliders for ▶ Run ----
#[allow(dead_code, unused)]
pub mod boti {
    //! `boti::slider("Kp", 0.02, 0.0, 0.1)` puts a slider in the Run panel and returns its value.
    //! Moving it runs the program again with the new value.
    //!
    //! `boti::chart("Speed").x_label("ms").line("speed", &speeds).hline(1000.0, "setpoint").show()`
    //! draws a line chart, and `boti::images("Edges").image("input", w, h, &pixels).show()` shows grayscale images.
    //! They all work by printing a special `@@boti {…}` line that the app turns into a picture.

    fn text(s: &str) -> String {
        let mut out = String::from("\"");
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                c if (c as u32) < 0x20 => out.push(' '),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }

    fn num(v: f64) -> String {
        if v.is_finite() { format!("{v}") } else { "null".to_string() }
    }

    fn env_key(name: &str) -> String {
        let id: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' }).collect();
        format!("BOTI_SLIDER_{id}")
    }

    /// A slider in the Run panel. Returns its current value: `default` on a normal run,
    /// the slider's position when the run was started by moving it.
    pub fn slider(name: &str, default: f64, min: f64, max: f64) -> f64 {
        let value = std::env::var(env_key(name)).ok().and_then(|s| s.parse::<f64>().ok()).unwrap_or(default).clamp(min, max);
        println!(
            "@@boti {{\"kind\":\"slider\",\"name\":{},\"min\":{},\"max\":{},\"default\":{},\"value\":{}}}",
            text(name), num(min), num(max), num(default), num(value)
        );
        value
    }

    /// Start a row of grayscale images; add them with `.image(…)` and finish with `.show()`.
    pub fn images(title: &str) -> Images {
        Images { title: title.to_string(), items: Vec::new() }
    }

    pub struct Images {
        title: String,
        items: Vec<String>,
    }

    impl Images {
        /// One image: `pixels` are 0 (black) … 255 (white), row by row, `width × height` of them.
        pub fn image(mut self, label: &str, width: usize, height: usize, pixels: &[u8]) -> Self {
            let px: Vec<String> = pixels.iter().take(width * height).map(|p| p.to_string()).collect();
            self.items.push(format!("{{\"label\":{},\"width\":{},\"height\":{},\"pixels\":[{}]}}", text(label), width, height, px.join(",")));
            self
        }
        pub fn show(self) {
            println!("@@boti {{\"kind\":\"images\",\"title\":{},\"images\":[{}]}}", text(&self.title), self.items.join(","));
        }
    }

    /// Start a line chart; add lines with `.line(…)` and finish with `.show()`.
    pub fn chart(title: &str) -> Chart {
        Chart { title: title.to_string(), x_label: String::new(), y_label: String::new(), x_range: None, series: Vec::new(), hlines: Vec::new() }
    }

    pub struct Chart {
        title: String,
        x_label: String,
        y_label: String,
        x_range: Option<(f64, f64)>,
        series: Vec<(String, Vec<f64>, bool)>,
        hlines: Vec<(f64, String)>,
    }

    impl Chart {
        pub fn x_label(mut self, label: &str) -> Self {
            self.x_label = label.to_string();
            self
        }
        pub fn y_label(mut self, label: &str) -> Self {
            self.y_label = label.to_string();
            self
        }
        /// The x value of the first and last point (for the axis numbers), e.g. `.x_range(0.0, 200.0)` for 0..200 ms.
        pub fn x_range(mut self, first: f64, last: f64) -> Self {
            self.x_range = Some((first, last));
            self
        }
        /// A line through the values (one point per value, evenly spaced).
        pub fn line<T: Copy + Into<f64>>(mut self, name: &str, values: &[T]) -> Self {
            self.series.push((name.to_string(), values.iter().map(|&v| v.into()).collect(), false));
            self
        }
        /// Like `line`, but drawn as steps: for on/off signals and values that jump.
        pub fn steps<T: Copy + Into<f64>>(mut self, name: &str, values: &[T]) -> Self {
            self.series.push((name.to_string(), values.iter().map(|&v| v.into()).collect(), true));
            self
        }
        /// A dashed horizontal line, e.g. the setpoint or a limit.
        pub fn hline<T: Into<f64>>(mut self, y: T, label: &str) -> Self {
            self.hlines.push((y.into(), label.to_string()));
            self
        }
        pub fn show(self) {
            let series: Vec<String> = self
                .series
                .iter()
                .map(|(name, data, step)| {
                    let data: Vec<String> = data.iter().map(|&v| num(v)).collect();
                    format!("{{\"name\":{},\"data\":[{}],\"step\":{}}}", text(name), data.join(","), step)
                })
                .collect();
            let hlines: Vec<String> = self.hlines.iter().map(|(y, label)| format!("{{\"y\":{},\"label\":{}}}", num(*y), text(label))).collect();
            let x_range = match self.x_range {
                Some((a, b)) => format!(",\"xRange\":[{},{}]", num(a), num(b)),
                None => String::new(),
            };
            println!(
                "@@boti {{\"kind\":\"plot\",\"title\":{},\"xLabel\":{},\"yLabel\":{}{},\"series\":[{}],\"hlines\":[{}]}}",
                text(&self.title), text(&self.x_label), text(&self.y_label), x_range, series.join(","), hlines.join(",")
            );
        }
    }
}
