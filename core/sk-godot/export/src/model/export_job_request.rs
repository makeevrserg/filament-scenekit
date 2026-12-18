use crate::model::ToolResolution;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ExportJobRequest {
    pub(crate) dir: PathBuf,
    pub(crate) bundle_path: Option<PathBuf>,
    pub(crate) matc: ToolResolution,
    pub(crate) basisu: ToolResolution,
}
