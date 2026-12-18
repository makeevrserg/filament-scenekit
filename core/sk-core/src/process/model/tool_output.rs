#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ToolOutput {
    pub is_success: bool,
    pub stdout: String,
    pub stderr: String,
}
