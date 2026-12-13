use crate::expr::model::Expr;
use serde_json::{Map, Value as Json};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub(crate) struct GraphNode {
    pub(crate) kind: String,
    pub(crate) consts: Map<String, Json>,
    pub(crate) links: HashMap<String, LinkTarget>,
    pub(crate) binding: Option<String>,
    pub(crate) expr: Option<Expr>,
    pub(crate) bool_output: bool,
    pub(crate) channels: HashMap<String, usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LinkTarget {
    pub(crate) node: usize,
    pub(crate) port: String,
}
