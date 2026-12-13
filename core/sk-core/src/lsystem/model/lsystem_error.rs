use crate::expr::model::ExprError;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum LSystemError {
    #[error("{0}")]
    Expr(#[from] ExprError),
    #[error("rule line {line}: {source}")]
    RuleLine {
        line: usize,
        #[source]
        source: Box<LSystemError>,
    },
    #[error("rule needs `pred=succ`")]
    MissingRuleEquals,
    #[error("empty predecessor")]
    EmptyPredecessor,
    #[error("bad predecessor {head}")]
    BadPredecessor { head: String },
    #[error("empty condition")]
    EmptyCondition,
    #[error("bad weight {text}")]
    BadWeight { text: String },
    #[error("unexpected parenthesis without a symbol")]
    UnexpectedParenthesis,
    #[error("unclosed parenthesis")]
    UnclosedParenthesis,
    #[error("argument of {symbol}: {source}")]
    ModuleArgument {
        symbol: char,
        #[source]
        source: Box<LSystemError>,
    },
    #[error("{value} is not a number")]
    NotANumber { value: String },
    #[error("unknown identifier {name}")]
    UnknownIdentifier { name: String },
    #[error("operator {operator}")]
    UnsupportedOperator { operator: String },
    #[error("{name} takes {expected} arguments")]
    WrongArity { name: String, expected: usize },
    #[error("unknown function {name}")]
    UnknownFunction { name: String },
}
