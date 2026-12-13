use std::error::Error;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ConversionError {
    #[error("failed to read manifest file '{}'", .path.display())]
    ReadFile {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("failed to parse manifest JSON")]
    ParseManifest {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("failed to serialize converted manifest JSON")]
    SerializeManifest {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("failed to write manifest file '{}'", .path.display())]
    WriteFile {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
