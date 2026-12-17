use godot::builtin::VariantType;

#[derive(Debug, thiserror::Error)]
pub(crate) enum ScriptValueError {
    #[error("cannot convert {found:?} to {expected}")]
    Convert {
        expected: &'static str,
        found: VariantType,
    },
    #[error("invalid operands {found:?} and String in operator ==")]
    Compare { found: VariantType },
    #[error("index {index} out of bounds of an array of size {size}")]
    Index { index: usize, size: usize },
    #[error("key {key} missing in dictionary")]
    MissingKey { key: String },
    #[error("call to {method} failed")]
    Call { method: String },
    #[error("string formatting error in {template}")]
    Format { template: String },
    #[error("global class {class_name} is not registered")]
    MissingClass { class_name: String },
}
