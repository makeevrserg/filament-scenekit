use std::error::Error;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum PixelError {
    #[error("only PNG and JPEG images are baked")]
    UnsupportedFormat,
    #[error("image too large")]
    ImageTooLarge,
    #[error("{bit_depth} bits per channel; only 8-bit images are baked")]
    UnsupportedBitDepth { bit_depth: String },
    #[error("palette left unexpanded")]
    UnexpandedPalette,
    #[error("JPEG has no header")]
    MissingJpegHeader,
    #[error("{format} JPEG is not supported; only RGB and grayscale are baked")]
    UnsupportedJpegFormat { format: String },
    #[error("decoded size does not match the image size")]
    SizeMismatch,
    #[error("PNG codec failed: {source}")]
    PngCodec {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("JPEG decode failed: {source}")]
    JpegDecode {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
