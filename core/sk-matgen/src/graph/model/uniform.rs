use crate::graph::model::Ty;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Uniform {
    pub(crate) name: String,
    pub(crate) ty: Ty,
    pub(crate) high: bool,
    pub(crate) path: String,
    pub(crate) node: Option<String>,
    pub(crate) input: Option<String>,
    pub(crate) kind: &'static str,
    pub(crate) default: Vec<f64>,
    pub(crate) assumed: bool,
    pub(crate) extra: Option<Value>,
}
