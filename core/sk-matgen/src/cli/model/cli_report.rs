#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CliReport {
    pub(crate) lines: Vec<String>,
    pub(crate) warnings: Vec<String>,
    pub(crate) failed: usize,
}
