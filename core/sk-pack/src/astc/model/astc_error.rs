use crate::pixel::model::PixelError;
use std::error::Error;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum AstcError {
    #[error(transparent)]
    Pixel(#[from] PixelError),
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("cannot run {}: {source}", path.display())]
    Spawn {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("basisu {arguments} failed: {tail}")]
    CommandFailed { arguments: String, tail: String },
    #[error("basisu wrote something that is not KTX2")]
    NotKtx2,
    #[error("ASTC KTX2 is truncated")]
    Truncated,
    #[error(
        "ASTC KTX2 header does not describe a {width}x{height} 4x4 texture with {expected_levels} levels"
    )]
    InvalidHeader {
        width: u32,
        height: u32,
        expected_levels: u32,
    },
    #[error("ASTC KTX2 level {level} has an unexpected size or range")]
    InvalidLevel { level: u32 },
    #[error(
        "decoded ASTC is {decoded_width}x{decoded_height}, the source is {source_width}x{source_height}"
    )]
    DecodedSizeMismatch {
        decoded_width: u32,
        decoded_height: u32,
        source_width: u32,
        source_height: u32,
    },
}
