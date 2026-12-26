use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RendererError {
    #[error(
        "the Filament renderer runs on macOS on Apple silicon, and on Linux and Windows on x86-64"
    )]
    UnsupportedSystem,
    #[error("the Filament renderer is not installed: {} is missing", path.display())]
    LibraryMissing { path: PathBuf },
    #[error(
        "the Filament renderer cannot read its own path {} in the character set of this system: \
         move the project to a folder with an English name, or set the system language to UTF-8 \
         and restart the editor",
        path.display()
    )]
    PathUnreadable { path: PathBuf },
    #[error("cannot load the Filament renderer {}: {message}", path.display())]
    LibraryRejected { path: PathBuf, message: String },
    #[error(
        "the Filament renderer {} has interface version {found}, this addon needs {expected}: \
         install the renderer of this addon version and restart the editor",
        path.display()
    )]
    VersionMismatch {
        path: PathBuf,
        found: i32,
        expected: i32,
    },
    #[error("cannot {operation}: {message}")]
    CallFailed { operation: String, message: String },
}
