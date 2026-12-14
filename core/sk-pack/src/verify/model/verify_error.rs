use sk_api::session::model::SessionError;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum VerifyError {
    #[error("source manifest: {source}")]
    SourceManifest {
        #[source]
        source: SessionError,
    },
    #[error("packed manifest: {source}")]
    PackedManifest {
        #[source]
        source: SessionError,
    },
    #[error("packed manifest describes a different scene")]
    DescriptionMismatch,
    #[error("trigger {name} answers differently")]
    TriggerMismatch { name: String },
    #[error("frame {tick} differs between the source and the packed manifest (motion: {motion})")]
    FrameMismatch { tick: usize, motion: bool },
}
