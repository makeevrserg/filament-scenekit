use std::error::Error;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum MeshError {
    #[error("{}: {source}", path.display())]
    ReadFile {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("{uri} not loaded")]
    NotLoaded { uri: String },
    #[error("{uri} has no bytes {start}..{end}")]
    SliceOutOfRange {
        uri: String,
        start: usize,
        end: usize,
    },
}
