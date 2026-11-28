// ▶ Run (F5) starts here. This example main() runs your async tasks on the virtual-clock executor.
// Move the sliders under the Run output to change the averaging window or the debounce time: the program runs again each time.
// A function you haven't written yet stops the program at its todo!() — write that one next.
// The checker ignores main(), so change it freely.
fn main() {
    let mark = |ok: bool, expected: &str| if ok { "✓".to_string() } else { format!("✗ expected {expected}") };

    // 1: a 10 ms ticker. The first cycle overruns (15 ms of work), the others take 3 ms.
    let ticks = Rc::new(RefCell::new(Vec::new()));
    let mut ex = Executor::new();
    let log = Rc::clone(&ticks);
    ex.spawn(async move {
        let mut ticker = Ticker::every_ms(10);
        for work in [15, 3, 3] {
            ticker.next().await;
            log.borrow_mut().push(now_ms());
            simulate_cpu_work(work);
        }
    });
    ex.run_until(100);
    let t = ticks.borrow().clone();
    println!("1. ticks at {t:?} ms  {}", mark(t == [10, 25, 30], "[10, 25, 30] (20 is late → at once at 25, then back on the 10 ms grid)"));

    // 2 and 3: sample a "potentiometer" every 5 ms (each read takes 2 ms) and average the last 4 values
    let mut ex = Executor::new();
    let samples = Channel::new(4);
    let averages = Rc::new(RefCell::new(Vec::new()));
    let mut fake_adc = [1000u16, 1040, 980, 1100, 1500, 1520].into_iter();
    let slow_read = move || { simulate_cpu_work(2); fake_adc.next().unwrap_or(0) };
    ex.spawn(sample_task(5, 6, slow_read, Rc::clone(&samples)));
    ex.spawn(averager_task(samples, 4, 6, Rc::clone(&averages)));
    ex.run_until(100);
    let got = averages.borrow().clone();
    let want = [(5, 1000.0), (10, 1020.0), (15, 1006.67), (20, 1030.0), (25, 1155.0), (30, 1275.0)];
    let times_ok = got.iter().map(|g| g.0).eq(want.iter().map(|w| w.0));
    let means_ok = got.len() == 6 && got.iter().zip(want).all(|(g, w)| (g.1 - w.1).abs() < 0.01);
    println!("2. sample times {:?} ms  {}", got.iter().map(|g| g.0).collect::<Vec<_>>(), mark(times_ok, "[5, 10, 15, 20, 25, 30] (timestamp before the slow read)"));
    println!("3. moving averages {:.2?}  {}", got.iter().map(|g| g.1).collect::<Vec<_>>(), mark(means_ok, "[1000, 1020, 1006.67, 1030, 1155, 1275]"));

    // 2 and 3 again, longer: 1 s of a noisy potentiometer that is turned up at 500 ms
    let window = boti::slider("averaging window", 4.0, 1.0, 32.0) as usize;
    let mut ex = Executor::new();
    let samples = Channel::new(4);
    let averages = Rc::new(RefCell::new(Vec::new()));
    let (mut seed, raw) = (7u32, Rc::new(RefCell::new(Vec::new())));
    let raw_log = Rc::clone(&raw);
    let noisy_pot = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let level = if now_ms() < 500 { 2000.0 } else { 3000.0 };
        let v = (level + ((seed >> 8) as f32 / 16_777_216.0 - 0.5) * 300.0) as u16;
        raw_log.borrow_mut().push(v);
        v
    };
    ex.spawn(sample_task(5, 200, noisy_pot, Rc::clone(&samples)));
    ex.spawn(averager_task(samples, window, 200, Rc::clone(&averages)));
    ex.run_until(1000);
    let means: Vec<f32> = averages.borrow().iter().map(|a| a.1).collect();
    boti::chart("ADC samples and your moving average").x_label("time (ms)").y_label("ADC counts").x_range(5.0, 1000.0)
        .line("raw samples", &raw.borrow()).line(&format!("average of {window}"), &means).show();

    // 4: a button with a 2 ms glitch at 20 ms, a bouncy press at 50 ms (held until 120) and a clean press at 200–260 ms
    let script = [(20, false), (22, true), (50, false), (51, true), (52, false), (120, true), (200, false), (260, true)];
    let run_button = |debounce: u64| {
        let mut ex = Executor::new();
        let presses = Channel::new(8);
        ex.spawn(button_task(ButtonPin::new(true, &script), debounce, Rc::clone(&presses)));
        ex.run_until(300);
        let mut found = Vec::new();
        while let Some(t) = presses.try_receive() {
            found.push(t);
        }
        found
    };
    let fixed = run_button(10);
    println!("4. presses with 10 ms debounce at {fixed:?} ms  {}", mark(fixed == [50, 200], "[50, 200] (glitch and bounce ignored)"));
    // try it: 1 ms also counts the glitch at 20 ms; above ~30 ms the glitch and the real press blur into one press "at 20 ms"
    let debounce = boti::slider("debounce (ms)", 10.0, 1.0, 50.0) as u64;
    let found = run_button(debounce);
    println!("   with {debounce} ms debounce: {} presses at {found:?} ms", found.len());
    let pin = ButtonPin::new(true, &script);
    let level: Vec<u8> = (0..300).map(|t| pin.level_at(t) as u8).collect();
    let pulses: Vec<u8> = (0..300).map(|t| found.iter().any(|&p| (p..p + 5).contains(&t)) as u8).collect(); // 5 ms wide, to be visible
    boti::chart("Button pin (1 = released) and the presses your task reported").x_label("time (ms)").x_range(0.0, 299.0)
        .steps("pin level", &level).steps("press reported", &pulses).show();
}
