use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct StagedFile {
    pub(crate) archive_path: String,
    pub(crate) disk_path: PathBuf,
}
