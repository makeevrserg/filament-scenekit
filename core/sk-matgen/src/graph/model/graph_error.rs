use thiserror::Error;

#[derive(Debug, Error)]
pub enum GraphError {
    #[error("missing node {id}")]
    MissingNode { id: String },
    #[error("{id}: unsupported node type {node_type}")]
    UnsupportedNodeType { id: String, node_type: String },
}
