use task::*;

fn viz(name: &str, json: String) {
    if let Ok(dir) = std::env::var("VIZ_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")), json);
    }
}

fn join<T: ToString>(v: &[T]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

#[test]
fn adc_endpoints() {
    assert_eq!(adc_to_millivolts(0), 0);
    assert_eq!(adc_to_millivolts(ADC_MAX), 3300, "full scale should be 3300 mV");
}

#[test]
fn adc_midscale_without_overflow() {
    assert_eq!(adc_to_millivolts(2048), 1650);
    assert_eq!(adc_to_millivolts(1000), 805);
    // plot a sine sweep through the learner's conversion
    let raw: Vec<u16> = (0..120)
        .map(|i| (2047.5 + 1800.0 * (i as f64 * 0.105).sin()) as u16)
        .collect();
    let mv: Vec<u32> = raw.iter().map(|&r| adc_to_millivolts(r)).collect();
    viz(
        "2_adc",
        format!(
            r#"{{"kind":"plot","title":"ADC sweep through adc_to_millivolts()","xLabel":"sample","series":[{{"name":"millivolts","data":[{}]}}],"hlines":[{{"y":3300,"label":"VREF"}}]}}"#,
            join(&mv)
        ),
    );
}

#[test]
fn brighten_dark_pixels() {
    assert_eq!(brighten(0, 40), 40);
    assert_eq!(brighten(100, 55), 155);
}

#[test]
fn brighten_keeps_white_white() {
    let (w, h) = (48usize, 32usize);
    let mut orig = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            // horizontal gradient with a bright disc in the middle
            let dx = x as i32 - 24;
            let dy = y as i32 - 16;
            let v = if dx * dx + dy * dy < 90 { 245 } else { (x * 255 / (w - 1)) as u8 };
            orig.push(v);
        }
    }
    let amount = 70u8;
    let yours: Vec<u8> = orig.iter().map(|&p| brighten(p, amount)).collect();
    let naive: Vec<u8> = orig.iter().map(|&p| p.wrapping_add(amount)).collect();
    viz(
        "1_image",
        format!(
            r#"{{"kind":"images","title":"brighten(pixel, 70)","images":[{{"label":"original","width":{w},"height":{h},"pixels":[{}]}},{{"label":"your brighten()","width":{w},"height":{h},"pixels":[{}]}},{{"label":"naive wrapping_add","width":{w},"height":{h},"pixels":[{}]}}]}}"#,
            join(&orig),
            join(&yours),
            join(&naive)
        ),
    );
    assert_eq!(brighten(250, 10), 255, "bright pixels must saturate at 255, not wrap to black");
    assert_eq!(brighten(255, 255), 255);
}

#[test]
fn elapsed_ticks_normal() {
    assert_eq!(elapsed_ticks(1_500, 1_000), 500);
}

#[test]
fn elapsed_ticks_across_timer_overflow() {
    assert_eq!(elapsed_ticks(10, u32::MAX - 5), 16, "the timer wrapped from u32::MAX to 0");
}

#[test]
fn average_small_values() {
    assert_eq!(average([1, 2, 3, 4, 5, 6, 7, 8]), 4);
    assert_eq!(average([2048; 8]), 2048);
}

#[test]
fn average_full_scale_values_do_not_overflow() {
    assert_eq!(average([60_000; 8]), 60_000);
    assert_eq!(average([65_535, 65_535, 0, 0, 65_535, 65_535, 0, 0]), 32_767);
}

#[test]
fn min_max_finds_extremes() {
    assert_eq!(min_max([5, 3, 9, 1, 7, 7, 2, 8]), (1, 9));
    assert_eq!(min_max([42; 8]), (42, 42));
    assert_eq!(min_max([0, 65_535, 1, 2, 3, 4, 5, 6]), (0, 65_535));
}
