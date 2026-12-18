#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ExportCliArgs {
    pub(crate) positional: Vec<String>,
    pub(crate) run_matgen: bool,
}
