use crate::expr::model::Expr;
use crate::manifest::model::Action;
use crate::timeline::model::LoopMode;

#[derive(Debug, Clone)]
pub(crate) struct StateRuntime {
    pub(crate) id: String,
    pub(crate) clip: Option<usize>,
    pub(crate) speed: f64,
    pub(crate) loop_mode: LoopMode,
    pub(crate) time_source: Option<Expr>,
    pub(crate) on_enter: Vec<Action>,
}
