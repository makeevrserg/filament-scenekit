use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Basisu {
    pub(crate) path: PathBuf,
}
