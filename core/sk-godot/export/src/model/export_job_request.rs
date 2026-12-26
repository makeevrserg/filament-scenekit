use crate::model::{CurrentBinding, ToolResolution};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ExportJobRequest {
    pub(crate) dir: PathBuf,
    pub(crate) bundle_path: Option<PathBuf>,
    pub(crate) matc: ToolResolution,
    pub(crate) basisu: ToolResolution,
    pub(crate) renderer_library: PathBuf,
    pub(crate) cache_root: PathBuf,
    pub(crate) bindings: Vec<CurrentBinding>,
}
