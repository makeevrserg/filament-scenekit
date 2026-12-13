use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CliArgs {
    pub(crate) folder: PathBuf,
    pub(crate) basisu: PathBuf,
}
