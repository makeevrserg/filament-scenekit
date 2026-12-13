use crate::lsystem::model::{Derived, Grammar, Values};

pub(crate) struct TurtleInput<'a> {
    pub(crate) grammar: &'a Grammar,
    pub(crate) derived: &'a Derived,
    pub(crate) values: &'a Values,
    pub(crate) growth: f64,
    pub(crate) params: &'a [f64],
    pub(crate) module_symbols: [bool; 128],
    pub(crate) pen_symbols: [bool; 128],
}
