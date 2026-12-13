use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Options {
    pub asset_root: Option<PathBuf>,
}
