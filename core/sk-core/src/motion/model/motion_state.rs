use crate::motion::model::ModuleSlot;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MotionState {
    pub(crate) slots: Vec<Vec<ModuleSlot>>,
    pub(crate) count: usize,
    pub(crate) revision: u64,
}
