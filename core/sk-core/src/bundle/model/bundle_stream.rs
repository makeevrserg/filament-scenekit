use crate::bundle::model::BundleCompression;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BundleStream {
    pub compression: BundleCompression,
    pub data_offset: u64,
    pub compressed_len: u32,
    pub uncompressed_len: u32,
}
