#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CompileReport {
    pub lines: Vec<String>,
    pub warnings: Vec<String>,
    pub failed: usize,
}
