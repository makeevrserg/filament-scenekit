use crate::lsystem::model::{ContextSpan, Item};

#[derive(Debug, Clone)]
pub(crate) struct Derived {
    pub(crate) items: Vec<Item>,
    pub(crate) args: Vec<f64>,
    pub(crate) contexts: Vec<f64>,
    pub(crate) context_at: Vec<ContextSpan>,
    pub(crate) truncated: bool,
    pub(crate) generation: u32,
    pub(crate) settled: bool,
}
