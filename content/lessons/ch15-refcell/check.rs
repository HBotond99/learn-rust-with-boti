use std::cell::{Cell, RefCell};
use std::rc::Rc;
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

fn new_adc() -> (Shared<AdcState>, Rc<Cell<u32>>) {
    (Rc::new(RefCell::new(AdcState::default())), Rc::new(Cell::new(0)))
}

#[test]
fn mock_alarm_records_through_shared_reference() {
    let alarm = MockAlarm::new();
    assert!(alarm.raised.borrow().is_empty(), "a new mock has no alarms");
    alarm.raise("lead off");
    let sink: &dyn AlarmSink = &alarm;
    sink.raise("battery low");
    assert_eq!(*alarm.raised.borrow(), vec!["lead off", "battery low"], "raise(&self) must append via the RefCell");
}

#[test]
fn spo2_thresholds_raise_the_right_alarm() {
    let alarm = MockAlarm::new();
    for spo2 in [98, 90, 89, 85, 84, 70] {
        check_spo2(spo2, &alarm);
    }
    assert_eq!(
        *alarm.raised.borrow(),
        vec!["SpO2 low: 89%", "SpO2 low: 85%", "SpO2 critical: 84%", "SpO2 critical: 70%"],
        "90 and above: silent; 85..=89: low; below 85: critical (one alarm per call)"
    );
}

#[test]
fn isr_hands_samples_to_the_main_loop() {
    let (adc, missed) = new_adc();
    let mut isr = make_isr(&adc, &missed);
    assert_eq!(Rc::strong_count(&adc), 2, "the ISR closure must own its own Rc clone of the state");
    assert_eq!(take_sample(&adc), None, "nothing converted yet");
    isr(2048);
    assert_eq!(take_sample(&adc), Some(2048), "the main loop collects the ISR's sample");
    assert_eq!(take_sample(&adc), None, "take() leaves None: each sample is collected once");
    isr(100);
    isr(4095);
    assert_eq!(adc.borrow().overruns, 1, "100 was overwritten before the main loop took it");
    assert_eq!(take_sample(&adc), Some(4095), "the newest sample wins");
    assert_eq!(adc.borrow().conversions, 3);
    assert_eq!(missed.get(), 0);
}

#[test]
fn isr_detects_busy_state_instead_of_panicking() {
    let (adc, missed) = new_adc();
    let mut isr = make_isr(&adc, &missed);
    {
        let reading = adc.borrow(); // the main loop is in the middle of reading…
        isr(1234); // …and the "interrupt" fires
        assert_eq!(reading.pending, None, "the ISR must not touch the state while it is borrowed");
    }
    assert_eq!(missed.get(), 1, "a conflicting borrow must be counted as a miss (use try_borrow_mut, not borrow_mut)");
    assert_eq!(adc.borrow().conversions, 0, "a missed conversion is not a handled conversion");
    isr(1235);
    assert_eq!(take_sample(&adc), Some(1235), "once the borrow ends, the ISR works again");
}

#[test]
fn slow_main_loop_causes_overruns() {
    // ISR fires every tick; the main loop only polls every 3rd tick,
    // and is busy (holding a borrow) on every 10th tick
    let (adc, missed) = new_adc();
    let mut isr = make_isr(&adc, &missed);
    let (mut signal, mut received, mut last) = (Vec::new(), Vec::new(), 2048.0f32);
    for tick in 0..120 {
        let raw = (2048.0 + 1500.0 * (tick as f32 * 0.08).sin()) as u16;
        signal.push(raw as f32);
        if tick % 10 == 9 {
            let _busy = adc.borrow();
            isr(raw);
        } else {
            isr(raw);
        }
        if tick % 3 == 2 {
            if let Some(s) = take_sample(&adc) {
                last = s as f32;
            }
        }
        received.push(last);
    }
    let s = adc.borrow();
    viz(
        "1_adc",
        format!(
            r#"{{"kind":"plot","title":"ISR every tick, main loop every 3rd: {} overruns, {} missed","xLabel":"tick","series":[{{"name":"ADC (ISR)","data":[{}]}},{{"name":"main loop sees","data":[{}],"step":true}}]}}"#,
            s.overruns,
            missed.get(),
            join(&signal),
            join(&received)
        ),
    );
    assert_eq!(missed.get(), 12, "every 10th tick the state is busy: 12 misses in 120 ticks");
    assert_eq!(s.conversions, 108, "120 ticks - 12 missed");
    assert_eq!(s.overruns, 68, "only every 3rd sample is collected, the rest overwrite each other");
}

#[test]
fn sensor_tree_builds_paths() {
    let bus = Node::new("i2c0");
    let imu = Node::new("imu");
    let accel = Node::new("accel");
    let gyro = Node::new("gyro");
    Node::attach(&bus, &imu);
    Node::attach(&imu, &accel);
    Node::attach(&imu, &gyro);
    assert_eq!(accel.path(), "i2c0/imu/accel");
    assert_eq!(bus.path(), "i2c0", "the root's path is just its name");
    assert_eq!(imu.child_names(), vec!["accel", "gyro"], "children in attach order");
    assert_eq!(gyro.parent().map(|p| p.name.clone()), Some("imu".to_string()));
    assert!(bus.parent().is_none());
}

#[test]
fn parent_links_are_weak() {
    let bus = Node::new("spi1");
    let adc = Node::new("ads1115");
    Node::attach(&bus, &adc);
    assert_eq!(Rc::strong_count(&bus), 1, "the child must NOT own its parent (use Weak), or there is a cycle");
    assert_eq!(Rc::weak_count(&bus), 1, "the child holds one Weak link to its parent");
    assert_eq!(Rc::strong_count(&adc), 2, "the parent owns an Rc clone of the child");
    drop(bus);
    assert!(adc.parent().is_none(), "after the bus is dropped, upgrade() gives None — no leak, no dangling pointer");
    assert_eq!(adc.path(), "ads1115", "an orphaned node is its own root");
    assert_eq!(Rc::strong_count(&adc), 1, "dropping the parent released its Rc of the child");
}
