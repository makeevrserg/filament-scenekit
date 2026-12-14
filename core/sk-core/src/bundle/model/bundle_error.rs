use std::error::Error;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BundleError {
    #[error("invalid bundle magic")]
    InvalidMagic,
    #[error("unsupported bundle version {version}")]
    UnsupportedVersion { version: u16 },
    #[error("unknown stream compression {code}")]
    UnknownCompression { code: u8 },
    #[error("bundle truncated at offset {offset}")]
    Truncated { offset: usize },
    #[error("invalid utf-8 entry path: {source}")]
    InvalidUtf8 {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("entry '{path}' references missing stream {stream_index}")]
    InvalidStreamIndex { path: String, stream_index: u16 },
    #[error("range {offset}..+{length} exceeds limit {limit}")]
    OutOfBounds {
        offset: u64,
        length: u64,
        limit: u64,
    },
    #[error("zstd decompression failed: {reason}")]
    Decompress { reason: String },
    #[error("decompressed stream size mismatch: expected {expected}, got {actual}")]
    SizeMismatch { expected: usize, actual: usize },
    #[error("bundle value exceeds binary field limit: {field}")]
    LimitExceeded { field: &'static str },
}
