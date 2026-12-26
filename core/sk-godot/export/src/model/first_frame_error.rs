use sk_godot_renderer::model::RendererError;
use std::error::Error as StdError;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum FirstFrameError {
    #[error(transparent)]
    Render(#[from] RendererError),
    #[error("cannot encode the picture: {source}")]
    Encode {
        source: Box<dyn StdError + Send + Sync>,
    },
    #[error("cannot write {}: {source}", path.display())]
    Write {
        path: PathBuf,
        source: Box<dyn StdError + Send + Sync>,
    },
}
