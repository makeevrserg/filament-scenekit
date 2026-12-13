use crate::statemachine::model::{Fade, StateRuntime, TransitionRuntime};
use std::time::Duration;

#[derive(Debug, Clone)]
pub(crate) struct LayerStateMachine {
    pub(crate) id: String,
    pub(crate) states: Vec<StateRuntime>,
    pub(crate) transitions: Vec<TransitionRuntime>,
    pub(crate) armed: Vec<bool>,
    pub(crate) pending: Vec<bool>,
    pub(crate) current: usize,
    pub(crate) elapsed: Duration,
    pub(crate) fade: Option<Fade>,
}
