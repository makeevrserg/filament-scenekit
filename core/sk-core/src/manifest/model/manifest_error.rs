use std::error::Error;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("invalid scene manifest: {source}")]
    Parse {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
