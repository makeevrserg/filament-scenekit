use sk_core::scene::model::SceneError;
use std::error::Error;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SessionError {
    #[error(transparent)]
    Scene(#[from] SceneError),
    #[error("empty command")]
    EmptyCommand,
    #[error("session already started")]
    AlreadyStarted,
    #[error("invalid command payload: {source}")]
    DecodeCommand {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
