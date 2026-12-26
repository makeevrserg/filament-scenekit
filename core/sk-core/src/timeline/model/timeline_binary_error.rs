use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TimelineBinaryError {
    #[error("invalid timeline binary magic")]
    InvalidMagic,
    #[error("unsupported timeline binary version {version}")]
    UnsupportedVersion { version: u32 },
    #[error("timeline binary truncated at offset {offset}")]
    Truncated { offset: usize },
    #[error("timeline binary has {remaining} trailing bytes")]
    TrailingBytes { remaining: usize },
    #[error("invalid timeline utf-8")]
    InvalidUtf8,
    #[error("invalid timeline keyframe flags {flags}")]
    InvalidFlags { flags: u8 },
    #[error("invalid timeline value tag {tag}")]
    InvalidValueTag { tag: u8 },
    #[error("invalid timeline bool value {value}")]
    InvalidBool { value: u8 },
    #[error("invalid timeline float value")]
    InvalidFloat,
    #[error("invalid timeline json payload: {reason}")]
    InvalidJson { reason: String },
    #[error("timeline binary exceeds u32 length limit")]
    LengthOverflow,
}
