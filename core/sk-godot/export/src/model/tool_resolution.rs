use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ToolResolution {
    Found { path: PathBuf },
    Missing { message: String },
}
