// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the slider under the Run output to give the little display more or fewer bytes: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let display_bytes = boti::slider("display width (bytes)", 11.0, 0.0, 16.0) as usize;
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: the checksum is the XOR of every byte between '$' and '*' (° is 2 bytes in UTF-8, both count)
    let cs = nmea_checksum("TEMP,23.5,°C");
    println!("1. nmea_checksum(\"TEMP,23.5,°C\") → 0x{cs:02X}  {}", mark(cs == 0x27, "0x27"));
    println!("   nmea_checksum(\"\") → {}  {}", nmea_checksum(""), mark(nmea_checksum("") == 0, "0"));

    // 2: build a line the way the sensor sends it ({:?} shows the invisible \r\n)
    let line = format_line("TEMP", 23.46, "°C");
    println!("2. format_line(\"TEMP\", 23.46, \"°C\") → {line:?}  {}", mark(line == "$TEMP,23.5,°C*27\r\n", "\"$TEMP,23.5,°C*27\\r\\n\""));

    // 3: read lines back. Good ones give Some(Reading), damaged ones must give None
    let good = parse_line(&line);
    let ok = good == Some(Reading { name: "TEMP".to_string(), value: 23.5, unit: "°C".to_string() });
    println!("3. parse_line(your line)        → {good:?}  {}", mark(ok, "Some(Reading { name: \"TEMP\", value: 23.5, unit: \"°C\" })"));
    let lower = parse_line("$HUM,41.0,%*6e\r\n"); // lowercase hex digits are fine too
    println!("   parse_line(\"$HUM,41.0,%*6e\") → {lower:?}  {}", mark(lower.as_ref().map(|r| r.value) == Some(41.0), "Some(Reading { name: \"HUM\", value: 41.0, … })"));
    let bad_value_line = format!("$TEMP,warm,°C*{:02X}", nmea_checksum("TEMP,warm,°C"));
    let broken = [
        ("$TEMP,23.5,°C*00", "wrong checksum"),
        ("TEMP,23.5,°C*27", "no '$' at the start"),
        ("$TEMP,23.5,°C", "no '*'"),
        ("$TEMP,23.5,°C*2", "only one hex digit"),
        (bad_value_line.as_str(), "value is not a number"),
    ];
    for (text, why) in broken {
        let r = parse_line(text);
        println!("   parse_line({text:?}) → {r:?}  {}", mark(r.is_none(), &format!("None ({why})")));
    }

    // 4: bytes vs. characters
    let (b, c) = unit_lengths("°C");
    println!("4. unit_lengths(\"°C\") → bytes = {b}, chars = {c}  {}", mark((b, c) == (3, 2), "bytes = 3, chars = 2"));
    let (b, c) = unit_lengths("C");
    println!("   unit_lengths(\"C\")  → bytes = {b}, chars = {c}  {}", mark((b, c) == (1, 1), "bytes = 1, chars = 1"));

    // 5: cut text for a small display without splitting the 2-byte ° in half
    let cut = fit_display("23.5 °C", 6);
    println!("5. fit_display(\"23.5 °C\", 6)  → {cut:?}  {}", mark(cut == "23.5 ", "\"23.5 \" (the ° would need bytes 5 and 6)"));
    let all = fit_display("23.5 °C", 50);
    println!("   fit_display(\"23.5 °C\", 50) → {all:?}  {}", mark(all == "23.5 °C", "\"23.5 °C\" (fits)"));
    let shown = fit_display("Temp 23.5 °C", display_bytes);
    // try 10, 11 and 12 on the slider: the 2-byte ° only appears once both of its bytes fit
    println!("   slider: a {display_bytes}-byte display shows [{shown}]  ({} of 13 bytes used)", shown.len());
}
