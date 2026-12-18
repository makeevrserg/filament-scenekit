use crate::model::ExportStepResult;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ExportProgress {
    pub(crate) step_index: usize,
    pub(crate) results: Vec<ExportStepResult>,
    pub(crate) is_done: bool,
    pub(crate) is_ok: bool,
    pub(crate) is_cancelled: bool,
}

impl ExportProgress {
    pub(crate) fn new() -> Self {
        Self {
            step_index: 0,
            results: Vec::new(),
            is_done: false,
            is_ok: false,
            is_cancelled: false,
        }
    }
}
