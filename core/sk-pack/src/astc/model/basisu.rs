use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Basisu {
    pub(crate) path: PathBuf,
}
