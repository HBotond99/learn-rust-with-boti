use task::app::{App, STATUS_LED_PIN};
use task::drivers::led::Led;
use task::hal::gpio::Output;
use task::pac::Gpio;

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

#[test]
fn output_new_enables_only_its_pin() {
    let mut regs = Gpio { enable: 0b0001, out: 0b1010 };
    let pin = Output::new(&mut regs, 5);
    assert_eq!(pin.pin(), 5);
    assert_eq!(regs.enable, 0b10_0001, "bit 5 set in ENABLE, bit 0 untouched");
    assert_eq!(regs.out, 0b1010, "creating an output must not change the OUT register");
}

#[test]
fn set_high_and_low_touch_only_their_own_bit() {
    let mut regs = Gpio { enable: 0, out: 0xF0F0_0000 };
    let pin = Output::new(&mut regs, 3);
    pin.set_high(&mut regs);
    assert_eq!(regs.out, 0xF0F0_0008, "set_high: OUT |= 1 << 3, every other bit unchanged");
    assert!(pin.is_set_high(&regs));
    pin.set_low(&mut regs);
    assert_eq!(regs.out, 0xF0F0_0000, "set_low: OUT &= !(1 << 3), every other bit unchanged");
    assert!(!pin.is_set_high(&regs));
}

#[test]
fn active_high_led_drives_the_pin_high() {
    let mut regs = Gpio::default();
    let led = Led::new(Output::new(&mut regs, 2), false);
    led.on(&mut regs);
    assert_eq!(regs.out, 1 << 2, "active-high LED on → pin HIGH");
    assert!(led.is_on(&regs));
    led.off(&mut regs);
    assert_eq!(regs.out, 0, "active-high LED off → pin LOW");
    assert!(!led.is_on(&regs));
}

#[test]
fn active_low_led_drives_the_pin_low() {
    let mut regs = Gpio { enable: 0, out: u32::MAX };
    let led = Led::new(Output::new(&mut regs, 8), true);
    led.on(&mut regs);
    assert_eq!(regs.out, !(1 << 8), "active-low LED on → GPIO8 LOW (the LED sinks current into the pin)");
    assert!(led.is_on(&regs), "is_on must account for active_low");
    led.off(&mut regs);
    assert_eq!(regs.out, u32::MAX, "active-low LED off → GPIO8 HIGH");
    assert!(!led.is_on(&regs));
}

#[test]
fn crate_root_reexports_the_led_driver() {
    // compiles only if `task::Led` and `task::drivers::led::Led` are the SAME type
    fn takes_root_led(led: &task::Led, regs: &Gpio) -> bool {
        led.is_on(regs)
    }
    let mut regs = Gpio::default();
    let led: Led = Led::new(Output::new(&mut regs, 1), false);
    led.on(&mut regs);
    assert!(takes_root_led(&led, &regs), "the re-exported Led must be the driver's Led");
}

#[test]
fn app_init_enables_the_status_led_and_leaves_it_off() {
    assert_eq!(STATUS_LED_PIN, 8, "the ESP32-C3 SuperMini's on-board LED is GPIO8");
    let mut regs = Gpio::default();
    let app = App::init(&mut regs);
    assert_eq!(regs.enable, 1 << 8, "init enables exactly GPIO8 as output");
    assert_eq!(regs.out & (1 << 8), 1 << 8, "active-low LED off → GPIO8 HIGH after init");
    assert!(!app.led().is_on(&regs));
}

#[test]
fn heartbeat_and_fault_blink_patterns() {
    let mut regs = Gpio::default();
    let app = App::init(&mut regs);
    let (mut normal, mut fault) = (Vec::new(), Vec::new());
    let (mut on_normal, mut on_fault) = (0, 0);
    for t in (0..3000).step_by(10) {
        app.tick(&mut regs, t, false);
        let lit = app.led().is_on(&regs);
        on_normal += lit as u32;
        normal.push(if lit { 1.0 } else { 0.0 });
        assert_eq!(regs.out & (1 << 8) == 0, lit, "t = {t} ms: lit LED ⇔ GPIO8 LOW (active-low)");

        app.tick(&mut regs, t, true);
        let lit = app.led().is_on(&regs);
        on_fault += lit as u32;
        fault.push(if lit { 2.5 } else { 1.5 });
    }
    viz(
        "1_blink",
        format!(
            r#"{{"kind":"plot","title":"Status LED from your App::tick() — 3 s","xLabel":"time (×10 ms)","yLabel":"LED","series":[{{"name":"heartbeat (normal)","data":[{}],"step":true}},{{"name":"fault blink","data":[{}],"step":true}}]}}"#,
            join(&normal),
            join(&fault)
        ),
    );
    assert_eq!(on_normal, 30, "heartbeat: on 100 ms of every 1000 ms → 30 of 300 samples");
    assert_eq!(on_fault, 150, "fault: on 100 ms of every 200 ms → 150 of 300 samples");
    assert_eq!(regs.enable, 1 << 8, "the application must not touch other pins");
}
