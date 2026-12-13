use crate::graph::model::GraphError;
use sk_core::scene::model::SceneError;
use std::error::Error;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MaterialError {
    #[error("{source}")]
    Json {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("manifest has no materialOverrides")]
    MissingOverrides,
    #[error("material without id")]
    MissingMaterialId,
    #[error("{id}: {source}")]
    Graph {
        id: String,
        #[source]
        source: GraphError,
    },
    #[error(transparent)]
    Scene(#[from] SceneError),
}
