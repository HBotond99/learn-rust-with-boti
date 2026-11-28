// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the slider under the Run output to brighten the picture more or less: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: String| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: 12-bit ADC readings → millivolts (0 … 4095 maps to 0 … 3300 mV)
    for (raw, want) in [(0, 0), (2048, 1650), (4095, 3300)] {
        let mv = adc_to_millivolts(raw);
        println!("1. adc_to_millivolts({raw:>4}) → {mv:>4} mV  {}", mark(mv == want, format!("{want} mV")));
    }

    // 2: brighten a pixel (0 = black, 255 = white); white must stay white
    for (p, a, want) in [(100, 50, 150), (240, 50, 255)] {
        let b = brighten(p, a);
        println!("2. brighten({p}, +{a}) → {b}  {}", mark(b == want, want.to_string()));
    }
    // ... and on a whole picture: a dark-to-white ramp, brightened by the slider amount
    let amount = boti::slider("brighten amount", 60.0, 0.0, 255.0) as u8;
    let (w, h) = (128, 24);
    let ramp: Vec<u8> = (0..w * h).map(|i| ((i % w) * 2) as u8).collect();
    let yours: Vec<u8> = ramp.iter().map(|&p| brighten(p, amount)).collect();
    let wrapped: Vec<u8> = ramp.iter().map(|&p| p.wrapping_add(amount)).collect();
    boti::images(&format!("Brightened by {amount}: the right end must stay white"))
        .image("original", w, h, &ramp)
        .image("your brighten()", w, h, &yours)
        .image("naive wrapping (white → black!)", w, h, &wrapped)
        .show();

    // 3: a free-running u32 timer, also across the wrap from u32::MAX back to 0
    let t = elapsed_ticks(5_000, 1_000);
    println!("3. elapsed_ticks(now 5000, before 1000) → {t} ticks  {}", mark(t == 4_000, "4000".into()));
    let t = elapsed_ticks(10, u32::MAX - 5);
    println!("   elapsed_ticks(now 10, before u32::MAX − 5) → {t} ticks (6 to reach the wrap, 10 after it)  {}", mark(t == 16, "16".into()));

    // 4 and 5: eight samples close to full scale; their sum (486 935) does not fit in a u16
    let samples: [u16; 8] = [60_000, 61_200, 59_800, 65_535, 60_400, 58_900, 60_100, 61_000];
    println!("   samples = {samples:?}");
    let avg = average(samples);
    println!("4. average(samples) → {avg}  {}", mark(avg == 60_866, "60866".into()));
    let (lo, hi) = min_max(samples);
    println!("5. min_max(samples) → smallest {lo}, largest {hi}  {}", mark((lo, hi) == (58_900, 65_535), "(58900, 65535)".into()));
}
