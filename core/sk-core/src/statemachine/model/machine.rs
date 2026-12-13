use crate::statemachine::model::{ChannelValue, LayerStateMachine};
use crate::timeline::model::Clip;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub(crate) struct Machine {
    pub(crate) clips: Arc<[Clip]>,
    pub(crate) layers: Vec<LayerStateMachine>,
    pub(crate) resets: Vec<ChannelValue>,
}
