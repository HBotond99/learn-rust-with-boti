use task::*;

fn viz(name: &str, json: String) {
    if let Ok(dir) = std::env::var("VIZ_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")), json);
    }
}

fn join_u8(v: &[u8]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// Deterministic pseudo-random noise in [-0.5, 0.5)
struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32 - 0.5
    }
}

/// A low-contrast 64×64 "X-ray phantom": grey levels only between ~100 and ~140
fn phantom() -> Image {
    let (w, h) = (64usize, 64usize);
    let mut rng = Lcg(12);
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let d = |cx: f32, cy: f32| ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            let mut v = 108.0 + 6.0 * (x as f32 / w as f32);
            if d(32.0, 32.0) < 24.0 {
                v = 122.0;
            }
            if d(24.0, 26.0) < 7.0 {
                v = 134.0;
            }
            if d(41.0, 38.0) < 5.0 {
                v = 114.0;
            }
            if (x as i32 - 44).abs() < 2 && (18..30).contains(&y) {
                v = 138.0;
            }
            pixels.push((v + 4.0 * rng.next()).round() as u8);
        }
    }
    Image { width: w, height: h, pixels }
}

fn temp_dir(test: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("imgtool-check-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("could not create a temp directory");
    dir
}

#[test]
fn config_build_reads_arguments_and_env() {
    // SAFETY (edition 2024: set_var is unsafe): these tests run with --test-threads=1
    unsafe { std::env::remove_var("IMGTOOL_VERBOSE") };
    let c = Config::build(&args(&["imgtool", "xray.pgm", "out.pgm", "threshold=90"])).expect("valid arguments");
    assert_eq!(c.input, "xray.pgm");
    assert_eq!(c.output, "out.pgm");
    assert_eq!(c.op, Operation::Threshold(90));
    assert!(!c.verbose, "IMGTOOL_VERBOSE is not set → verbose = false");

    unsafe { std::env::set_var("IMGTOOL_VERBOSE", "1") };
    let c = Config::build(&args(&["imgtool", "a.pgm", "b.pgm", "invert", "extra"])).expect("extra arguments are ignored");
    unsafe { std::env::remove_var("IMGTOOL_VERBOSE") };
    assert!(c.verbose, "IMGTOOL_VERBOSE is set → verbose = true");
    assert_eq!(c.op, Operation::Invert);
}

#[test]
fn operations_are_parsed_and_bad_arguments_rejected() {
    assert_eq!(parse_operation("invert"), Ok(Operation::Invert));
    assert_eq!(parse_operation("equalize"), Ok(Operation::Equalize));
    assert_eq!(parse_operation("threshold=128"), Ok(Operation::Threshold(128)));
    assert_eq!(parse_operation("threshold=0"), Ok(Operation::Threshold(0)));
    assert_eq!(parse_operation("threshold=255"), Ok(Operation::Threshold(255)));
    assert!(parse_operation("threshold=256").is_err(), "256 doesn't fit a u8 threshold");
    assert!(parse_operation("threshold=abc").is_err(), "not a number");
    assert!(parse_operation("threshold=").is_err(), "missing number");
    assert!(parse_operation("blur").is_err(), "unknown operation");
    assert!(parse_operation("Invert").is_err(), "operations are case-sensitive");

    match Config::build(&args(&["imgtool", "in.pgm", "out.pgm"])) {
        Err(msg) => assert!(msg.contains("usage"), "too few arguments → a usage message, got {msg:?}"),
        Ok(c) => panic!("3 arguments must be rejected, got {c:?}"),
    }
    assert!(Config::build(&args(&["imgtool"])).is_err(), "no arguments at all");
    assert!(Config::build(&[]).is_err(), "an empty slice must not panic");
    assert!(Config::build(&args(&["imgtool", "in.pgm", "out.pgm", "sharpen"])).is_err(), "unknown operation");
}

#[test]
fn pgm_header_with_comment_is_parsed() {
    let mut file = b"P5\n# exported by the microscope camera\n4 2\n255\n".to_vec();
    file.extend_from_slice(&[0, 32, 64, 96, 128, 160, 192, 255]);
    let img = parse_pgm(&file).expect("valid P5 file with a comment");
    assert_eq!((img.width, img.height), (4, 2));
    assert_eq!(img.pixels, [0, 32, 64, 96, 128, 160, 192, 255]);

    // first pixel is 32 = ASCII space: only ONE whitespace byte may be skipped after maxval
    let mut file = b"P5 3 1 255 ".to_vec();
    file.extend_from_slice(&[32, 10, 7, 99]);
    let img = parse_pgm(&file).expect("single-line header, data starting with a 'space' pixel, trailing byte");
    assert_eq!(img.pixels, [32, 10, 7], "pixel values 32 and 10 look like whitespace but are data");
}

#[test]
fn broken_pgm_files_are_rejected() {
    let cases: [(&[u8], &str); 8] = [
        (b"", "empty file"),
        (b"P2\n2 1\n255\n0 255", "ASCII PGM (P2) is not supported"),
        (b"P6\n1 1\n255\nabc", "colour PPM (P6)"),
        (b"P5\nfour 2\n255\n12345678", "width is not a number"),
        (b"P5\n2 2\n65535\n12345678", "16-bit maxval"),
        (b"P5\n0 2\n255\n", "zero width"),
        (b"P5\n4 2\n255\n123", "only 3 of 8 pixel bytes"),
        (b"P5\n4 2", "header ends early"),
    ];
    for (bytes, why) in cases {
        assert!(parse_pgm(bytes).is_err(), "must be rejected: {why}");
    }
}

#[test]
fn to_pgm_writes_an_exact_header_and_round_trips() {
    let img = Image { width: 3, height: 2, pixels: vec![1, 2, 3, 250, 251, 252] };
    let bytes = to_pgm(&img);
    let header = b"P5\n3 2\n255\n";
    assert_eq!(&bytes[..header.len()], header, "header must be exactly P5\\n3 2\\n255\\n");
    assert_eq!(&bytes[header.len()..], &img.pixels[..], "followed by the raw pixels");
    assert_eq!(parse_pgm(&bytes), Ok(img), "parse_pgm(to_pgm(img)) must give img back");
}

#[test]
fn invert_and_threshold() {
    let mut img = Image { width: 5, height: 1, pixels: vec![0, 100, 127, 128, 255] };
    img.apply(Operation::Invert);
    assert_eq!(img.pixels, [255, 155, 128, 127, 0], "invert: 255 − v");
    img.apply(Operation::Threshold(128));
    assert_eq!(img.pixels, [255, 255, 255, 0, 0], "threshold: v >= 128 → 255, else 0");
}

#[test]
fn equalize_maps_levels_through_the_cdf() {
    let mut img = Image { width: 6, height: 1, pixels: vec![40, 80, 80, 120, 160, 200] };
    img.equalize();
    assert_eq!(img.pixels, [0, 102, 102, 153, 204, 255], "cdf = 1,3,4,5,6; cdf_min = 1; (cdf−1)·255/5");
    let mut flat = Image { width: 2, height: 2, pixels: vec![77; 4] };
    flat.apply(Operation::Equalize);
    assert_eq!(flat.pixels, [77; 4], "a uniform image must stay unchanged (no division by zero)");
}

#[test]
fn equalize_stretches_a_low_contrast_phantom() {
    let before = phantom();
    let mut eq = before.clone();
    eq.apply(Operation::Equalize);
    let mut th = eq.clone();
    th.apply(Operation::Threshold(200));
    viz(
        "1_phantom",
        format!(
            r#"{{"kind":"images","title":"Low-contrast phantom → equalize → threshold=200","images":[{{"label":"input (levels {}–{})","width":64,"height":64,"pixels":[{}]}},{{"label":"equalized","width":64,"height":64,"pixels":[{}]}},{{"label":"equalized + threshold","width":64,"height":64,"pixels":[{}]}}]}}"#,
            before.pixels.iter().min().unwrap(),
            before.pixels.iter().max().unwrap(),
            join_u8(&before.pixels),
            join_u8(&eq.pixels),
            join_u8(&th.pixels)
        ),
    );
    assert_eq!((eq.width, eq.height, eq.pixels.len()), (64, 64, 4096), "size must not change");
    assert_eq!(eq.pixels.iter().min(), Some(&0), "darkest level → 0");
    assert_eq!(eq.pixels.iter().max(), Some(&255), "brightest level → 255");
    for i in 0..before.pixels.len() {
        for j in [i + 1, i + 64] {
            if j < before.pixels.len() && before.pixels[i] < before.pixels[j] {
                assert!(eq.pixels[i] <= eq.pixels[j], "equalization must be monotonic (pixel {i} vs {j})");
            }
        }
    }
}

#[test]
fn run_processes_a_file_end_to_end() {
    let dir = temp_dir("run");
    let input = dir.join("phantom.pgm");
    let output = dir.join("phantom_inv.pgm");
    let img = phantom();
    std::fs::write(&input, to_pgm(&img)).unwrap();
    let config = Config {
        input: input.to_string_lossy().into_owned(),
        output: output.to_string_lossy().into_owned(),
        op: Operation::Invert,
        verbose: true,
    };
    if let Err(e) = run(config) {
        panic!("run() failed on a valid file: {e}");
    }
    let written = std::fs::read(&output).expect("run() must write the output file");
    let mut expected = img.clone();
    expected.invert();
    assert_eq!(parse_pgm(&written), Ok(expected), "the output file must hold the inverted image");

    let missing = Config {
        input: dir.join("does_not_exist.pgm").to_string_lossy().into_owned(),
        output: dir.join("never.pgm").to_string_lossy().into_owned(),
        op: Operation::Equalize,
        verbose: false,
    };
    assert!(run(missing).is_err(), "a missing input file must be an Err, not a panic");

    let junk = dir.join("junk.pgm");
    std::fs::write(&junk, b"hello").unwrap();
    let bad = Config { input: junk.to_string_lossy().into_owned(), output: dir.join("x.pgm").to_string_lossy().into_owned(), op: Operation::Invert, verbose: false };
    assert!(run(bad).is_err(), "a non-PGM input file must be an Err");
    let _ = std::fs::remove_dir_all(&dir);
}
