use crate::pack::model::PackError;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum CliError {
    #[error(
        "usage: sk-pack <scene folder> [--basisu <path>] [--bundle <out.sks>] [--bundle-only] [--profile android|ios|desktop|universal|mobile] [--mobile-materials <dir>] [--desktop-materials <dir>] [--level <1..22>]"
    )]
    Usage,
    #[error(
        "unknown bundle profile: {value} (expected android, ios, desktop, universal or mobile)"
    )]
    InvalidProfile { value: String },
    #[error("invalid compression level: {value} (expected integer in 1..=22)")]
    InvalidLevel { value: String },
    #[error("--bundle-only requires --bundle <out.sks>")]
    MissingBundleOutput,
    #[error("sk-pack {}: {source}", folder.display())]
    Pack {
        folder: PathBuf,
        #[source]
        source: PackError,
    },
}
