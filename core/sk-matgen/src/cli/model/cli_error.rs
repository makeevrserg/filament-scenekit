use crate::material::model::CompileError;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum CliError {
    #[error(
        "usage: sk-matgen <manifest.json> <outDir> [--compile desktop|desktop-mobile|ios|android|validate] [--matc <path>] [--matc-arg <arg>]..."
    )]
    Usage,
    #[error(transparent)]
    Compile(#[from] CompileError),
}
