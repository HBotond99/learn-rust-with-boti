//! Chapter 15.5–15.6 — RefCell, Rc<RefCell<T>> and Weak
//! Press Ctrl+Enter to compile and run the tests.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

// ---------- 1. interior mutability for a mock ----------

/// Something that can raise an alarm (a buzzer, a nurse-call line, a log).
pub trait AlarmSink {
    fn raise(&self, msg: &str);
}

/// A test double that records every alarm.
pub struct MockAlarm {
    pub raised: RefCell<Vec<String>>,
}

impl MockAlarm {
    /// TODO 1: empty alarm list
    pub fn new() -> MockAlarm {
        todo!()
    }
}

impl AlarmSink for MockAlarm {
    /// TODO 1: record msg (note: only &self!)
    fn raise(&self, msg: &str) {
        todo!()
    }
}

/// TODO 1: < 85 → "SpO2 critical: <n>%", < 90 → "SpO2 low: <n>%", else nothing
pub fn check_spo2(spo2: u8, sink: &impl AlarmSink) {
    todo!()
}

// ---------- 2./3. an ADC shared between main loop and ISR ----------

pub type Shared<T> = Rc<RefCell<T>>;

#[derive(Debug, Default)]
pub struct AdcState {
    /// Latest sample not yet collected by the main loop.
    pub pending: Option<u16>,
    /// Conversions handled by the ISR.
    pub conversions: u32,
    /// Samples overwritten before the main loop took them.
    pub overruns: u32,
}

/// TODO 2: the "interrupt handler": try_borrow_mut, store the sample,
/// count overruns; if the state is busy, count a miss instead
pub fn make_isr(state: &Shared<AdcState>, missed: &Rc<Cell<u32>>) -> impl FnMut(u16) {
    todo!();
    |_raw| {}
}

/// TODO 3: main loop: take the pending sample (leaving None)
pub fn take_sample(state: &RefCell<AdcState>) -> Option<u16> {
    todo!()
}

// ---------- 4. a sensor tree with Weak parent links ----------

pub struct Node {
    pub name: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Node {
    /// TODO 4: a node without parent or children
    pub fn new(name: &str) -> Rc<Node> {
        todo!()
    }

    /// TODO 4: child gets a Weak link to parent, parent owns an Rc of child
    pub fn attach(parent: &Rc<Node>, child: &Rc<Node>) {
        todo!()
    }

    /// TODO 4: the parent, if it is still alive
    pub fn parent(&self) -> Option<Rc<Node>> {
        todo!()
    }

    /// TODO 4: "root/…/self"
    pub fn path(&self) -> String {
        todo!()
    }

    /// TODO 4: children's names in attach order
    pub fn child_names(&self) -> Vec<String> {
        todo!()
    }
}
