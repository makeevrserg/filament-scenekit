use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum ExprError {
    #[error("bad number {text}")]
    BadNumber { text: String },
    #[error("unexpected '{ch}'")]
    UnexpectedChar { ch: char },
    #[error("unexpected {token} in '{source_text}'")]
    UnexpectedTrailingToken { token: String, source_text: String },
    #[error("unexpected {token}")]
    UnexpectedToken { token: String },
    #[error("expression ends early")]
    UnexpectedEnd,
    #[error("expected {expected}")]
    ExpectedToken { expected: String },
    #[error("unknown identifier {name}")]
    UnknownIdentifier { name: String },
    #[error("{name} takes {expected} arguments")]
    WrongArity { name: String, expected: usize },
    #[error("sqrt: the argument is negative")]
    NegativeSqrt,
    #[error("unknown function {name}")]
    UnknownFunction { name: String },
}
