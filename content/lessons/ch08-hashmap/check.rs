use std::collections::HashMap;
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

fn join_u8(v: &[u8]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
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
const H: usize = 48;

/// Low-contrast phantom: a soft gradient, a slightly brighter disc and a darker bar, plus sensor noise.
/// All intensities land roughly in 100..150.
fn phantom() -> Vec<u8> {
    let mut rng = Lcg(11);
    let mut img = Vec::with_capacity(W * H);
    for y in 0..H {
        for x in 0..W {
            let (dx, dy) = (x as f32 - 30.0, y as f32 - 20.0);
            let disc = if dx * dx + dy * dy < 100.0 { 14.0 } else { 0.0 };
            let bar = if (8..16).contains(&x) && (26..42).contains(&y) { -10.0 } else { 0.0 };
            let v = 112.0 + 0.4 * x as f32 + 0.2 * y as f32 + disc + bar + 6.0 * rng.next();
            img.push(v.clamp(0.0, 255.0) as u8);
        }
    }
    img
}

fn spread(img: &[u8]) -> (u8, u8) {
    (*img.iter().min().unwrap(), *img.iter().max().unwrap())
}

#[test]
fn histogram_counts_each_intensity() {
    let h = histogram(&[10, 10, 20, 255, 10]);
    assert_eq!(h.get(&10), Some(&3), "intensity 10 appears 3 times");
    assert_eq!(h.get(&20), Some(&1));
    assert_eq!(h.get(&255), Some(&1));
    assert_eq!(h.len(), 3, "only intensities that occur get an entry");
    assert_eq!(h.get(&0), None, "no zero-count entries");
    assert!(histogram(&[]).is_empty(), "empty image → empty histogram");
}

#[test]
fn most_frequent_breaks_ties_deterministically() {
    assert_eq!(most_frequent(&histogram(&[5, 7, 7, 9])), Some(7));
    let tie = histogram(&[200, 200, 30, 30, 90, 90, 255]);
    for _ in 0..20 {
        assert_eq!(most_frequent(&tie), Some(30), "30, 90 and 200 tie with 2 each → the smallest intensity wins, whatever the map order");
    }
    assert_eq!(most_frequent(&HashMap::new()), None, "empty histogram → None");
}

#[test]
fn dense_histogram_matches_the_hashmap() {
    let img = phantom();
    let dense = dense_histogram(&img);
    let sparse = histogram(&img);
    for v in 0..=255u8 {
        let expected = sparse.get(&v).copied().unwrap_or(0);
        assert_eq!(dense[v as usize], expected, "dense_histogram and histogram disagree at intensity {v}");
    }
    assert_eq!(dense.iter().sum::<u32>(), (W * H) as u32, "the counts must add up to the number of pixels");
}

#[test]
fn lut_for_a_small_example() {
    let lut = equalization_lut(&histogram(&[10, 10, 20, 30]));
    assert_eq!(lut[10], 0, "the darkest present intensity maps to 0");
    assert_eq!(lut[20], 128, "cdf(20)=3, cdf_min=2, total=4 → (1×255 + 1)/2 = 128");
    assert_eq!(lut[30], 255, "the brightest present intensity maps to 255");
    assert_eq!(lut[0], 0, "below the darkest intensity → 0");
    assert_eq!(lut[25], 128, "between 20 and 30 the cdf is flat");
    assert_eq!(lut[255], 255, "above the brightest intensity → 255");
}

#[test]
fn lut_is_identity_when_there_is_nothing_to_stretch() {
    let flat = equalization_lut(&histogram(&[77; 64]));
    let empty = equalization_lut(&HashMap::new());
    for v in 0..256 {
        assert_eq!(flat[v], v as u8, "single-intensity image → identity table (no division by zero), wrong at {v}");
        assert_eq!(empty[v], v as u8, "empty histogram → identity table, wrong at {v}");
    }
}

#[test]
fn lut_is_monotonic() {
    let lut = equalization_lut(&histogram(&phantom()));
    for v in 1..256 {
        assert!(lut[v] >= lut[v - 1], "a brighter input must never become darker: lut[{}]={} > lut[{v}]={}", v - 1, lut[v - 1], lut[v]);
    }
}

#[test]
fn apply_lut_maps_every_pixel() {
    let mut invert = [0u8; 256];
    for v in 0..256 {
        invert[v] = 255 - v as u8;
    }
    assert_eq!(apply_lut(&[0, 100, 255], &invert), vec![255, 155, 0], "every pixel p becomes lut[p]");
    assert_eq!(apply_lut(&[], &invert), Vec::<u8>::new(), "empty image stays empty");
}

#[test]
fn equalization_stretches_a_low_contrast_image() {
    let img = phantom();
    let hist = histogram(&img);
    let lut = equalization_lut(&hist);
    let out = apply_lut(&img, &lut);
    let after = dense_histogram(&out);
    let before = dense_histogram(&img);
    let (lo, hi) = spread(&img);
    let (lo2, hi2) = spread(&out);
    viz(
        "1_images",
        format!(
            r#"{{"kind":"images","title":"Histogram equalization with your lookup table","images":[{{"label":"input ({lo}–{hi})","width":{W},"height":{H},"pixels":[{}]}},{{"label":"equalized ({lo2}–{hi2})","width":{W},"height":{H},"pixels":[{}]}}]}}"#,
            join_u8(&img),
            join_u8(&out)
        ),
    );
    let f = |h: &[u32; 256]| h.iter().map(|&c| c as f32).collect::<Vec<f32>>();
    viz(
        "2_histograms",
        format!(
            r#"{{"kind":"plot","title":"Histogram before and after equalization","xLabel":"intensity","yLabel":"pixels","series":[{{"name":"before","data":[{}],"step":true}},{{"name":"after","data":[{}],"step":true}}]}}"#,
            join(&f(&before)),
            join(&f(&after))
        ),
    );
    assert!(hi - lo < 80, "sanity: the input should be low contrast, spans {lo}–{hi}");
    assert_eq!(out.len(), img.len(), "output must have one pixel per input pixel");
    assert_eq!(lo2, 0, "after equalization the darkest pixel is 0");
    assert_eq!(hi2, 255, "after equalization the brightest pixel is 255");
    let dark_half = out.iter().filter(|&&p| p < 128).count() as f32 / out.len() as f32;
    assert!((dark_half - 0.5).abs() < 0.1, "equalized → about half the pixels below 128, got {:.0} %", dark_half * 100.0);
}
