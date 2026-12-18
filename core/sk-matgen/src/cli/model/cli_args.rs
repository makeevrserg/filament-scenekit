use crate::material::model::CompilePreset;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CliArgs {
    pub(crate) manifest: PathBuf,
    pub(crate) out_dir: PathBuf,
    pub(crate) matc: PathBuf,
    pub(crate) preset: Option<CompilePreset>,
    pub(crate) extra: Vec<String>,
}
