use crate::bundle::model::BundleProfile;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct BundleOptions {
    pub(crate) output: PathBuf,
    pub(crate) profile: BundleProfile,
    pub(crate) mobile_materials: Option<PathBuf>,
    pub(crate) desktop_materials: Option<PathBuf>,
    pub(crate) compression_level: i32,
}
