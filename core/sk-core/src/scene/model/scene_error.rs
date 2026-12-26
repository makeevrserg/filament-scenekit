use crate::binding::model::BindingError;
use crate::curl::model::CurlBinaryError;
use crate::manifest::model::ManifestError;
use crate::timeline::model::TimelineBinaryError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SceneError {
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    #[error(transparent)]
    Binding(#[from] BindingError),
    #[error(transparent)]
    Curl(#[from] CurlBinaryError),
    #[error(transparent)]
    Timeline(#[from] TimelineBinaryError),
}
