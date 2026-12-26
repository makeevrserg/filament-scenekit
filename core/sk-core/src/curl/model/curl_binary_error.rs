use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CurlBinaryError {
    #[error("invalid curl binary magic")]
    InvalidMagic,
    #[error("unsupported curl binary version {version}")]
    UnsupportedVersion { version: u32 },
    #[error("curl binary truncated at offset {offset}")]
    Truncated { offset: usize },
    #[error("curl binary has {remaining} trailing bytes")]
    TrailingBytes { remaining: usize },
    #[error("invalid curl node utf-8")]
    InvalidUtf8,
    #[error("invalid curl slot {slot}")]
    InvalidSlot { slot: i32 },
    #[error("curl path {index} has zero length")]
    ZeroLengthPath { index: usize },
    #[error("curl ended index {index} out of bounds for {path_count} paths")]
    EndedOutOfBounds { index: u32, path_count: usize },
}
