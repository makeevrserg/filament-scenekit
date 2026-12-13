use crate::statemachine::model::FadeCurve;
use crate::value::model::Value;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Fade {
    pub(crate) source: FadeSource,
    pub(crate) elapsed: Duration,
    pub(crate) duration: Duration,
    pub(crate) curve: FadeCurve,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum FadeSource {
    Live {
        state: usize,
        elapsed: Duration,
        pause: bool,
    },
    Snapshot(HashMap<usize, Value>),
}
