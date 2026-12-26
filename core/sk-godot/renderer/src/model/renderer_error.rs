use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RendererError {
    #[error("the Filament renderer runs only on macOS on Apple silicon")]
    UnsupportedSystem,
    #[error("the Filament renderer is not installed: {} is missing", path.display())]
    LibraryMissing { path: PathBuf },
    #[error("macOS cannot load the Filament renderer {}: {message}", path.display())]
    LibraryRejected { path: PathBuf, message: String },
    #[error(
        "the Filament renderer {} has interface version {found}, this addon needs {expected}: \
         install the library of this addon version and restart the editor",
        path.display()
    )]
    VersionMismatch {
        path: PathBuf,
        found: u32,
        expected: u32,
    },
    #[error("cannot {operation}: {message}")]
    CallFailed { operation: String, message: String },
}
