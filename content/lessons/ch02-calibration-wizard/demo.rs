// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// Move the tolerance slider under the Run output to make the wizard stricter or looser: the program runs again.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    // ✓ when your answer matches the task, ✗ with the expected answer otherwise
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // The examples from the task: a 10.0 kg reference weight, ±0.05 kg tolerance
    println!("Checks with the task's examples (10.0 kg weight, ±0.05 kg):");

    // 1: text in, number out
    let r = parse_reading("  2.50 \n");
    println!("1. parse_reading(\"  2.50 \\n\") → {r:?}  {}", mark(r == Ok(2.5), "Ok(2.5)"));
    let r = parse_reading("2,6");
    println!("   parse_reading(\"2,6\")       → {}  {}", if r.is_ok() { "a number" } else { "an error (comma is not a decimal point)" }, mark(r.is_err(), "Err(…)"));

    // 2: below, inside or above the band 9.95 ..= 10.05
    let c = compare_reading(9.8, 10.0, 0.05);
    println!("2. compare_reading(9.8 kg)  → {c:?}  {}", mark(c == std::cmp::Ordering::Less, "Less"));
    let c = compare_reading(10.05, 10.0, 0.05);
    println!("   compare_reading(10.05 kg) → {c:?}  (exactly on the edge counts as inside) {}", mark(c == std::cmp::Ordering::Equal, "Equal"));

    // 3: the wizard's reply to one typed line
    for (line, want) in [("9.8", "too low"), ("10.2", "too high"), ("10.02", "ok"), ("abc", "invalid"), ("nan", "invalid")] {
        let reply = respond(line, 10.0, 0.05);
        println!("3. respond({line:?}) → {reply:?}  {}", mark(reply == want, &format!("{want:?}")));
    }

    // 4: a whole session: too low, a typo, then a good reading → accepted after 3 lines
    let s = run_wizard(&["9.8", "x", "10.02"], 10.0, 0.05);
    println!("4. run_wizard([\"9.8\", \"x\", \"10.02\"]) → {s:?}  {}", mark(s == Ok(3), "Ok(3)"));
    let s = run_wizard(&["9.8", "q", "10.02"], 10.0, 0.05);
    println!("   run_wizard([\"9.8\", \"q\", \"10.02\"]) → {s:?}  {}", mark(s == Err("aborted"), "Err(\"aborted\")"));

    // Now you are the operator: type readings into the console below, "q" to quit
    let target = 10.0;
    let tolerance = boti::slider("tolerance (kg)", 0.05, 0.01, 0.5) as f32;
    println!();
    println!("Put the {target} kg weight on the load cell and type the display reading (ok between {:.2} and {:.2} kg, q to quit):", target - tolerance, target + tolerance);
    let mut used = 0;
    for line in std::io::stdin().lines() {
        let Ok(line) = line else { break };
        if line.trim() == "q" {
            println!("  aborted, bye!");
            break;
        }
        used += 1;
        let reply = respond(&line, target, tolerance);
        println!("  you typed {:?} → {reply}", line.trim());
        if reply == "ok" {
            println!("  Calibration accepted after {used} line(s).");
            break;
        }
    }
}
