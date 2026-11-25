use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Const(f32),
    Input,
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Gain(f32, Box<Expr>),
}

impl Expr {
    pub fn eval(&self, x: f32) -> f32 {
        match self {
            Expr::Const(c) => *c,
            Expr::Input => x,
            Expr::Add(a, b) => a.eval(x) + b.eval(x),
            Expr::Mul(a, b) => a.eval(x) * b.eval(x),
            Expr::Gain(k, e) => k * e.eval(x),
        }
    }

    pub fn node_count(&self) -> usize {
        match self {
            Expr::Const(_) | Expr::Input => 1,
            Expr::Add(a, b) | Expr::Mul(a, b) => 1 + a.node_count() + b.node_count(),
            Expr::Gain(_, e) => 1 + e.node_count(),
        }
    }

    pub fn fold_constants(self) -> Expr {
        match self {
            Expr::Add(a, b) => match (a.fold_constants(), b.fold_constants()) {
                (Expr::Const(x), Expr::Const(y)) => Expr::Const(x + y),
                (a, b) => Expr::Add(Box::new(a), Box::new(b)),
            },
            Expr::Mul(a, b) => match (a.fold_constants(), b.fold_constants()) {
                (Expr::Const(x), Expr::Const(y)) => Expr::Const(x * y),
                (a, b) => Expr::Mul(Box::new(a), Box::new(b)),
            },
            Expr::Gain(k, e) => match e.fold_constants() {
                Expr::Const(c) => Expr::Const(k * c),
                e => Expr::Gain(k, Box::new(e)),
            },
            leaf => leaf,
        }
    }
}

pub struct SampleBuf {
    data: Box<[f32]>,
}

impl SampleBuf {
    pub fn zeroed(len: usize) -> SampleBuf {
        SampleBuf { data: vec![0.0; len].into_boxed_slice() }
    }
}

impl Deref for SampleBuf {
    type Target = [f32];
    fn deref(&self) -> &[f32] {
        &self.data
    }
}

impl DerefMut for SampleBuf {
    fn deref_mut(&mut self) -> &mut [f32] {
        &mut self.data
    }
}

pub type Log = Rc<RefCell<Vec<String>>>;

pub struct MotorGuard {
    name: String,
    log: Log,
}

impl MotorGuard {
    pub fn start(name: &str, log: &Log) -> MotorGuard {
        log.borrow_mut().push(format!("{name} on"));
        MotorGuard { name: name.to_string(), log: Rc::clone(log) }
    }
}

impl Drop for MotorGuard {
    fn drop(&mut self) {
        self.log.borrow_mut().push(format!("{} off", self.name));
    }
}

pub struct CalTable {
    pub offsets_mv: Vec<i32>,
}

pub struct Channel {
    table: Rc<CalTable>,
    index: usize,
}

impl Channel {
    pub fn new(table: &Rc<CalTable>, index: usize) -> Channel {
        Channel { table: Rc::clone(table), index }
    }

    pub fn correct(&self, raw_mv: i32) -> i32 {
        raw_mv - self.table.offsets_mv[self.index]
    }
}

pub fn table_users(table: &Rc<CalTable>) -> usize {
    Rc::strong_count(table)
}
