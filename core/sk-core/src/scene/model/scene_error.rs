use crate::binding::model::BindingError;
use crate::manifest::model::ManifestError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SceneError {
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    #[error(transparent)]
    Binding(#[from] BindingError),
}
