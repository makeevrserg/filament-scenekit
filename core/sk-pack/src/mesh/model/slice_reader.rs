use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SliceReader {
    pub(crate) root: PathBuf,
    pub(crate) files: HashMap<String, Vec<u8>>,
}
