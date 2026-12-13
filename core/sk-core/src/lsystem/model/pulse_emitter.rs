use crate::lsystem::model::PulseTable;
use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub(crate) struct Emitter {
    pub(crate) live: VecDeque<LivePulse>,
    pub(crate) next: Option<f64>,
    pub(crate) emitted: u64,
    pub(crate) table: Option<PulseTable>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LivePulse {
    pub(crate) born: f64,
    pub(crate) speed: f64,
    pub(crate) route: f32,
}
