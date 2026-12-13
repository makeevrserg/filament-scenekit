use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BindingError {
    #[error("unknown binding {id}")]
    Unknown { id: String },
    #[error("{id} is a trigger, fire it")]
    IsTrigger { id: String },
    #[error("{id} is not a trigger")]
    NotTrigger { id: String },
}
