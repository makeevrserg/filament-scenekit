#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum SkError {
    #[error("invalid scene json: {reason}")]
    InvalidJson { reason: String },
    #[error("command: {reason}")]
    Command { reason: String },
    #[error("bundle: {reason}")]
    Bundle { reason: String },
}
