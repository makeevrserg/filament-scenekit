use crate::manifest::model::Action;
use crate::statemachine::model::{ExitTrigger, FadeCurve, TransitionCondition};
use std::time::Duration;

#[derive(Debug, Clone)]
pub(crate) struct TransitionRuntime {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) conditions: Vec<TransitionCondition>,
    pub(crate) exit: Option<ExitTrigger>,
    pub(crate) duration: Duration,
    pub(crate) pause: bool,
    pub(crate) curve: FadeCurve,
    pub(crate) actions: Vec<Action>,
}
