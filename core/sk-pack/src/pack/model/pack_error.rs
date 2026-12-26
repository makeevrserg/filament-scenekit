use crate::astc::model::AstcError;
use crate::mesh::model::MeshError;
use crate::pixel::model::PixelError;
use crate::verify::model::VerifyError;
use sk_api::session::model::SessionError;
use sk_core::bundle::model::BundleError;
use sk_core::timeline::model::TimelineBinaryError;
use std::error::Error;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PackError {
    #[error(transparent)]
    Bundle(#[from] BundleError),
    #[error(transparent)]
    Mesh(#[from] MeshError),
    #[error(transparent)]
    Timeline(#[from] TimelineBinaryError),
    #[error(transparent)]
    Verify(#[from] VerifyError),
    #[error("zstd compress failed: {source}")]
    Compress {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("bundle has no entries in {}", folder.display())]
    EmptyBundle { folder: PathBuf },
    #[error("materials directory missing: {}", path.display())]
    MissingMaterialsDir { path: PathBuf },
    #[error("{}: {source}", path.display())]
    Pixel {
        path: PathBuf,
        #[source]
        source: PixelError,
    },
    #[error("{}: {source}", path.display())]
    Astc {
        path: PathBuf,
        #[source]
        source: AstcError,
    },
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("{}: {source}", path.display())]
    ParseJson {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("serialize manifest failed: {source}")]
    SerializeJson {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error(
        "image {image} is sampled both as sRGB and as linear data; one baked file cannot serve both"
    )]
    ConflictingColorSpace { image: usize },
    #[error("{} has no file name", path.display())]
    MissingFileName { path: PathBuf },
    #[error("datablock {index} missing in the manifest tree")]
    MissingDatablock { index: usize },
    #[error("manifest has no {part}")]
    MissingField { part: String },
    #[error("bake curl paths: {source}")]
    BakeCurl {
        #[source]
        source: SessionError,
    },
    #[error("{path} entry {index} is not an object")]
    InvalidEntry { path: String, index: usize },
    #[error("cancelled")]
    Cancelled,
}
