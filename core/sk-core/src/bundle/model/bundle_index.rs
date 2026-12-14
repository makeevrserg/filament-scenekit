use crate::bundle::model::{BundleEntry, BundleStream};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleIndex {
    pub streams: Vec<BundleStream>,
    pub entries: Vec<BundleEntry>,
}
