//! Chapter 15.1–15.4 — Box, Deref, Drop and Rc
//! Press Ctrl+Enter to compile and run the tests.

use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

/// A signal-processing expression, evaluated once per sample.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Const(f32),
    Input,
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Gain(f32, Box<Expr>),
}

impl Expr {
    /// TODO 1: evaluate the tree for one input sample x
    pub fn eval(&self, x: f32) -> f32 {
        todo!()
    }

    /// TODO 2: number of nodes in the tree
    pub fn node_count(&self) -> usize {
        todo!()
    }

    /// TODO 3: bottom-up constant folding
    pub fn fold_constants(self) -> Expr {
        todo!()
    }
}

/// A fixed-length sample buffer, allocated once.
pub struct SampleBuf {
    data: Box<[f32]>,
}

impl SampleBuf {
    /// TODO 4: allocate `len` zeros
    pub fn zeroed(len: usize) -> SampleBuf {
        todo!()
    }
}

/// TODO 4: SampleBuf acts like a [f32] slice
impl Deref for SampleBuf {
    type Target = [f32];
    fn deref(&self) -> &[f32] {
        todo!()
    }
}

impl DerefMut for SampleBuf {
    fn deref_mut(&mut self) -> &mut [f32] {
        todo!()
    }
}

/// A shared event log.
pub type Log = Rc<RefCell<Vec<String>>>;

/// Switches a motor on when created and off when dropped.
pub struct MotorGuard {
    name: String,
    log: Log,
}

impl MotorGuard {
    /// TODO 5: log "<name> on" and keep a clone of the Rc
    pub fn start(name: &str, log: &Log) -> MotorGuard {
        todo!()
    }
}

impl Drop for MotorGuard {
    /// TODO 5: log "<name> off"
    fn drop(&mut self) {
        // (no todo!() here: a panic inside drop during unwinding aborts the test run)
    }
}

/// Per-channel ADC offset calibration, shared by all channels.
pub struct CalTable {
    pub offsets_mv: Vec<i32>,
}

/// One ADC channel that uses a shared calibration table.
pub struct Channel {
    table: Rc<CalTable>,
    index: usize,
}

impl Channel {
    /// TODO 6: store a clone of the Rc
    pub fn new(table: &Rc<CalTable>, index: usize) -> Channel {
        todo!()
    }

    /// TODO 6: raw_mv - offsets_mv[index]
    pub fn correct(&self, raw_mv: i32) -> i32 {
        todo!()
    }
}

/// TODO 6: number of owners of the table
pub fn table_users(table: &Rc<CalTable>) -> usize {
    todo!()
}
