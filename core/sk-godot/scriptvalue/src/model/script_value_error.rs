use godot::builtin::VariantType;
use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub enum ScriptValueError {
    #[error("cannot convert {found:?} to {expected}")]
    Convert {
        expected: &'static str,
        found: VariantType,
    },
    #[error("cannot convert {found:?} to {expected}")]
    ConvertFailed {
        expected: &'static str,
        found: VariantType,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("invalid operands {found:?} and String in operator ==")]
    Compare { found: VariantType },
    #[error("index {index} out of bounds of an array of size {size}")]
    Index { index: usize, size: usize },
    #[error("key {key} missing in dictionary")]
    MissingKey { key: String },
    #[error("call to {method} failed")]
    Call { method: String },
    #[error("call to {method} failed")]
    CallFailed {
        method: String,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("string formatting error in {template}")]
    Format { template: String },
}
