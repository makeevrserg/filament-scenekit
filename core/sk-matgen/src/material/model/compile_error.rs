use crate::material::model::MaterialError;
use std::error::Error;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CompileError {
    #[error("cannot read {}: {source}", path.display())]
    ReadManifest {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("error: {0}")]
    Generate(#[from] MaterialError),
    #[error("cannot create {}: {source}", path.display())]
    CreateDir {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("cannot clean {}: {source}", path.display())]
    CleanDir {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("write failed: {source}")]
    WriteOutput {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("cancelled")]
    Cancelled,
}
