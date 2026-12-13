use crate::graph::model::{GraphNode, NodeState};
use crate::value::model::Value;

#[derive(Debug, Clone)]
pub(crate) struct Graph {
    pub(crate) nodes: Vec<GraphNode>,
    pub(crate) state: Vec<NodeState>,
    pub(crate) memo: Vec<Option<Value>>,
    pub(crate) visiting: Vec<bool>,
}
