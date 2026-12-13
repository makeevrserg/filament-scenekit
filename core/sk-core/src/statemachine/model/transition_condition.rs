use crate::expr::model::Expr;
use crate::value::model::Value;

#[derive(Debug, Clone)]
pub(crate) enum TransitionCondition {
    Fired(String),
    Compare {
        binding_id: String,
        op: String,
        value: Option<Value>,
    },
    Expr(Option<Expr>),
}
