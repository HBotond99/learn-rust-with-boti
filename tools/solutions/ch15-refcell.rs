use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

pub trait AlarmSink {
    fn raise(&self, msg: &str);
}

pub struct MockAlarm {
    pub raised: RefCell<Vec<String>>,
}

impl MockAlarm {
    pub fn new() -> MockAlarm {
        MockAlarm { raised: RefCell::new(Vec::new()) }
    }
}

impl AlarmSink for MockAlarm {
    fn raise(&self, msg: &str) {
        self.raised.borrow_mut().push(msg.to_string());
    }
}

pub fn check_spo2(spo2: u8, sink: &impl AlarmSink) {
    if spo2 < 85 {
        sink.raise(&format!("SpO2 critical: {spo2}%"));
    } else if spo2 < 90 {
        sink.raise(&format!("SpO2 low: {spo2}%"));
    }
}

pub type Shared<T> = Rc<RefCell<T>>;

#[derive(Debug, Default)]
pub struct AdcState {
    pub pending: Option<u16>,
    pub conversions: u32,
    pub overruns: u32,
}

pub fn make_isr(state: &Shared<AdcState>, missed: &Rc<Cell<u32>>) -> impl FnMut(u16) {
    let state = Rc::clone(state);
    let missed = Rc::clone(missed);
    move |raw| match state.try_borrow_mut() {
        Ok(mut s) => {
            s.conversions += 1;
            if s.pending.is_some() {
                s.overruns += 1;
            }
            s.pending = Some(raw);
        }
        Err(_) => missed.set(missed.get() + 1),
    }
}

pub fn take_sample(state: &RefCell<AdcState>) -> Option<u16> {
    state.borrow_mut().pending.take()
}

pub struct Node {
    pub name: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Node {
    pub fn new(name: &str) -> Rc<Node> {
        Rc::new(Node {
            name: name.to_string(),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    pub fn attach(parent: &Rc<Node>, child: &Rc<Node>) {
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(Rc::clone(child));
    }

    pub fn parent(&self) -> Option<Rc<Node>> {
        self.parent.borrow().upgrade()
    }

    pub fn path(&self) -> String {
        match self.parent() {
            Some(p) => format!("{}/{}", p.path(), self.name),
            None => self.name.clone(),
        }
    }

    pub fn child_names(&self) -> Vec<String> {
        self.children.borrow().iter().map(|c| c.name.clone()).collect()
    }
}
