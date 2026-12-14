use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct BundleReport {
    pub(crate) output: PathBuf,
    pub(crate) entry_count: usize,
    pub(crate) stream_count: usize,
    pub(crate) raw_bytes: usize,
    pub(crate) bundle_bytes: usize,
}
