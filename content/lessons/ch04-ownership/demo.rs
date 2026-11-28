// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };
    let resets = || PINS_RESET.load(std::sync::atomic::Ordering::SeqCst);

    // 1: the buffer moves into push_sample and comes back in the return value
    let mut buffer: Vec<u16> = Vec::new();
    for sample in [100, 200, 300, 400] {
        buffer = push_sample(buffer, sample, 3); // `buffer` is given away, then replaced by what comes back
        println!("1. push_sample(+{sample}, capacity 3) → {buffer:?}");
    }
    println!("   after 4 pushes the oldest sample (100) fell out  {}", mark(buffer == [200, 300, 400], "[200, 300, 400]"));
    let empty = push_sample(vec![1, 2], 3, 0);
    println!("   push_sample(.., capacity 0) → {empty:?}  {}", mark(empty.is_empty(), "[]"));

    // 2: the frame moves in, and comes back together with its checksum
    let frame: Vec<u8> = vec![0x02, 0x10, 0xA5, 0x03];
    let (sum, frame) = frame_checksum(frame);
    println!("2. frame_checksum → 0x{sum:02X}, frame back: {frame:02X?}  {}", mark(sum == 0xB4 && frame == [0x02, 0x10, 0xA5, 0x03], "0xB4 and the same 4 bytes"));

    // 3: interleaved two-lead ECG [I, II, I, II, …]; the input Vec is consumed
    let interleaved: Vec<i16> = vec![10, -5, 12, -4, 15, -3, 11];
    let (lead_i, lead_ii) = split_channels(interleaved);
    println!("3. split_channels → lead I = {lead_i:?}, lead II = {lead_ii:?}  {}", mark(lead_i == [10, 12, 15, 11] && lead_ii == [-5, -4, -3], "[10, 12, 15, 11] and [-5, -4, -3]"));
    // (try printing `interleaved` here: the compiler says it was moved)

    // 4: the pin moves into blink and must come back, or we could never use LED 13 again
    let led = OutputPin::new(13);
    let led = blink(led, 5);
    println!("4. blink(led, 5) → pin {} back, toggled {} times, now {}  {}", led.number(), led.toggles(), if led.is_high() { "high (on)" } else { "low (off)" }, mark(led.toggles() == 5 && led.is_high(), "5 toggles, high"));

    // 5: release keeps the pin: when it is dropped, Drop resets it and counts that in PINS_RESET
    let before = resets();
    let number = release(led);
    let dropped = resets() - before;
    println!("5. release(led) → pin {number}, reset {dropped} time(s) by Drop  {}", mark(number == 13 && dropped == 1, "pin 13, reset exactly once"));
    // `led` is gone now: using it below this line would not compile
}
