use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum ToolResolution {
    Found { path: PathBuf },
    Missing { message: String },
}
