// ▶ Run (F5) starts here. This example main() calls your functions and shows what they return.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    // In a program the crate root is `crate::` (the tests call it `task::`).
    // If this doesn't compile yet, fix the visibility first (TODOs 1, 3, 4, 6, 8): the errors point at the paths below.
    let mut regs = crate::pac::Gpio::default();
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 2: the HAL layer drives GPIO2 directly; GPIO5 is already high and must stay high
    let pin2 = crate::hal::gpio::Output::new(&mut regs, 2);
    regs.out = 1 << 5;
    pin2.set_high(&mut regs);
    println!("2. pin 2 set_high → out = {:#012b}  {}", regs.out, mark(regs.out == 0b100100, "0b0000100100 (bits 2 and 5)"));
    pin2.set_low(&mut regs);
    println!("   pin 2 set_low  → out = {:#012b}  {}", regs.out, mark(regs.out == 0b100000, "0b0000100000 (only bit 5 left)"));

    // 5: the driver layer, through the re-export crate::Led (TODO 8)
    let red = crate::Led::new(crate::hal::gpio::Output::new(&mut regs, 3), false); // active-high: lit when HIGH
    red.on(&mut regs);
    let (lit, high) = (red.is_on(&regs), regs.out & (1 << 3) != 0);
    println!("5. active-high LED on  → is_on = {lit}, pin 3 {}  {}", if high { "HIGH" } else { "LOW" }, mark(lit && high, "lit, pin HIGH"));
    red.off(&mut regs);
    let (lit, high) = (red.is_on(&regs), regs.out & (1 << 3) != 0);
    println!("   active-high LED off → is_on = {lit}, pin 3 {}  {}", if high { "HIGH" } else { "LOW" }, mark(!lit && !high, "dark, pin LOW"));

    // 7: the app layer drives the SuperMini's active-low LED on GPIO8. Sample it every 10 ms for 3 s.
    let app = crate::app::App::init(&mut regs);
    let pin = crate::app::STATUS_LED_PIN;
    println!("7. App::init → status LED on GPIO{pin}, is_on = {}  {}", app.led().is_on(&regs), mark(!app.led().is_on(&regs), "false (starts dark)"));
    let (mut normal, mut fault, mut pin_level) = (Vec::new(), Vec::new(), Vec::new());
    for t_ms in (0..3000).step_by(10) {
        app.tick(&mut regs, t_ms, false);
        normal.push(app.led().is_on(&regs) as u8);
        pin_level.push((regs.out >> pin & 1) as u8);
        app.tick(&mut regs, t_ms, true);
        fault.push(app.led().is_on(&regs) as u8);
    }
    let blinks = |v: &[u8]| v.windows(2).filter(|w| w[1] > w[0]).count() + v[0] as usize; // count off→on edges (and a flash already on at t = 0)
    let (n, f) = (blinks(&normal), blinks(&fault));
    println!("   heartbeat: {n} flashes in 3 s  {}", mark(n == 3, "3 (one per second)"));
    println!("   fault:     {f} flashes in 3 s  {}", mark(f == 15, "15 (every 200 ms)"));

    // stack the three on/off signals so they don't hide each other
    let lift = |v: &[u8], by: u8| v.iter().map(|&x| x + by).collect::<Vec<u8>>();
    boti::chart("Status LED from App::tick (each line: low = off, high = on)")
        .x_label("time (ms)")
        .x_range(0.0, 2990.0)
        .steps("fault = true: LED lit", &lift(&fault, 4))
        .steps("fault = false: LED lit", &lift(&normal, 2))
        .steps("fault = false: GPIO8 pin HIGH (active-low, so inverted)", &pin_level)
        .show();
}
