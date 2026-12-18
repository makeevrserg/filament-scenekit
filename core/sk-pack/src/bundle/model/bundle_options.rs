use crate::bundle::model::BundleProfile;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BundleOptions {
    pub output: PathBuf,
    pub profile: BundleProfile,
    pub mobile_materials: Option<PathBuf>,
    pub desktop_materials: Option<PathBuf>,
    pub compression_level: i32,
}

impl BundleOptions {
    pub const DEFAULT_COMPRESSION_LEVEL: i32 = 19;
}
