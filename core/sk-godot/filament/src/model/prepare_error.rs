use crate::model::SceneStoreError;
use sk_godot_renderer::model::RendererError;
use sk_matgen::material::model::CompileError;

#[derive(Debug, thiserror::Error)]
pub(crate) enum PrepareError {
    #[error(transparent)]
    Renderer(#[from] RendererError),
    #[error("{message}")]
    CompilerMissing { message: String },
    #[error(transparent)]
    Store(SceneStoreError),
    #[error("cannot compile the materials: {0}")]
    Compile(CompileError),
    #[error("cannot compile the materials:\n{message}")]
    Materials { message: String },
    #[error("cancelled")]
    Cancelled,
}

impl From<SceneStoreError> for PrepareError {
    fn from(error: SceneStoreError) -> Self {
        match error {
            SceneStoreError::Cancelled => Self::Cancelled,
            other => Self::Store(other),
        }
    }
}

impl From<CompileError> for PrepareError {
    fn from(error: CompileError) -> Self {
        match error {
            CompileError::Cancelled => Self::Cancelled,
            other => Self::Compile(other),
        }
    }
}
