#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ExportStepResult {
    pub(crate) key: &'static str,
    pub(crate) code: i64,
    pub(crate) output: String,
}
