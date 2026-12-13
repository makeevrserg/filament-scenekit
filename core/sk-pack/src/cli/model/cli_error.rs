use crate::pack::model::PackError;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum CliError {
    #[error("usage: sk-pack <scene folder> [--basisu <path>]")]
    Usage,
    #[error("sk-pack {}: {source}", folder.display())]
    Pack {
        folder: PathBuf,
        #[source]
        source: PackError,
    },
}
