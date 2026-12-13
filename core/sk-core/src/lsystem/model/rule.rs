use crate::lsystem::model::{Arg, Module};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Rule {
    pub(crate) predecessor: char,
    pub(crate) params: Vec<String>,
    pub(crate) condition: Option<Arg>,
    pub(crate) successor: Vec<Module>,
    pub(crate) weight: Option<f64>,
}
