// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the slider under the Run output to try another threshold: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let ok = |good: bool, expected: &str| if good { "✓".to_string() } else { format!("✗ expected {expected}") };
    let t = boti::slider("threshold", 110.0, 0.0, 255.0) as u8;

    // 1 · operations as they would come from the command line
    for (i, (s, want)) in [("invert", Ok(Operation::Invert)), ("threshold=128", Ok(Operation::Threshold(128))), ("threshold=300", Err(())), ("blur", Err(()))].into_iter().enumerate() {
        let got = parse_operation(s);
        println!("{} parse_operation({s:?}) → {got:?}  {}", if i == 0 { "1." } else { "  " }, ok(got.map_err(|_| ()) == want, &format!("{want:?}")));
    }

    // 2 · a Config from fake command-line arguments (program, input, output, operation)
    let args: Vec<String> = ["imgtool", "boti_in.pgm", "boti_out.pgm", "equalize"].iter().map(|s| s.to_string()).collect();
    let config = Config::build(&args);
    println!("2. Config::build(4 args) → {config:?}");
    let short = Config::build(&args[..2]);
    println!("   Config::build(2 args) → {short:?}  {}", ok(matches!(short, Err(m) if m.contains("usage")), "Err containing \"usage\""));

    // 3 · a 64×64 PGM file in memory: a dim, low-contrast photo of a ring (values only 70..150)
    let (w, h) = (64usize, 64usize);
    let mut bytes = format!("P5\n# made by Boti\n{w} {h}\n255\n").into_bytes();
    for y in 0..h {
        for x in 0..w {
            let r = (((x as f32 - 32.0).powi(2) + (y as f32 - 32.0).powi(2)).sqrt() - 18.0).abs();
            let ring = if r < 6.0 { 50.0 } else { 0.0 };
            let noise = ((x * 7 + y * 13) % 11) as f32;
            bytes.push((80.0 + x as f32 * 0.3 + ring + noise) as u8);
        }
    }
    let img = parse_pgm(&bytes).expect("Boti's test image is a valid PGM");
    println!("3. parse_pgm → {}×{} image, {} pixels  {}", img.width, img.height, img.pixels.len(), ok(img.width == 64 && img.height == 64 && img.pixels.len() == 4096, "64×64, 4096 pixels"));
    println!("   parse_pgm(magic P2) → {:?}  {}", parse_pgm(b"P2\n1 1\n255\n\x00"), ok(parse_pgm(b"P2\n1 1\n255\n\x00").is_err(), "Err"));

    // 4 · write it back out: header + pixels
    let out = to_pgm(&img);
    let header = String::from_utf8_lossy(&out[..out.len().min(13)]).to_string();
    println!("4. to_pgm → header {header:?}, {} bytes  {}", out.len(), ok(out.starts_with(b"P5\n64 64\n255\n") && out.len() == 13 + 4096, "\"P5\\n64 64\\n255\\n\" + 4096 bytes"));

    // 5 · the image operations, each on a fresh copy
    let (mut inv, mut thr, mut eq) = (img.clone(), img.clone(), img.clone());
    inv.invert();
    thr.threshold(t);
    eq.equalize();
    let mut small = Image { width: 4, height: 1, pixels: vec![10, 20, 30, 40] };
    small.equalize();
    println!("5. invert: pixel 0 {} → {}  {}", img.pixels[0], inv.pixels[0], ok(inv.pixels[0] == 255 - img.pixels[0], &format!("{}", 255 - img.pixels[0])));
    println!("   threshold({t}): {} of 4096 pixels became white", thr.pixels.iter().filter(|&&p| p == 255).count());
    println!("   equalize [10, 20, 30, 40] → {:?}  {}", small.pixels, ok(small.pixels == [0, 85, 170, 255], "[0, 85, 170, 255]"));
    let range = |i: &Image| (*i.pixels.iter().min().unwrap(), *i.pixels.iter().max().unwrap());
    println!("   equalize stretches the brightness range {:?} → {:?}", range(&img), range(&eq));
    let mut via_apply = img.clone();
    via_apply.apply(Operation::Invert);
    println!("   apply(Invert) gives the same as invert()  {}", ok(via_apply == inv, "the inverted image"));
    boti::images("Your image operations").image("input", w, h, &img.pixels).image("invert", w, h, &inv.pixels)
        .image(&format!("threshold({t})"), w, h, &thr.pixels).image("equalize", w, h, &eq.pixels).show();

    // 6 · the whole tool: write boti_in.pgm in the current folder, run it, read boti_out.pgm back
    std::fs::write("boti_in.pgm", &bytes).expect("could not write boti_in.pgm");
    if let Ok(cfg) = config {
        let result = run(cfg).map_err(|e| e.to_string());
        let written = std::fs::read("boti_out.pgm").ok().and_then(|b| parse_pgm(&b).ok());
        println!("6. run(equalize) → {result:?}, boti_out.pgm matches equalize()  {}", ok(written.as_ref() == Some(&eq), "the equalized image in boti_out.pgm"));
    }
}
