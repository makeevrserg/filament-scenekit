#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum ExportStepOutcome {
    Finished { code: i64, output: String },
    Cancelled,
}
