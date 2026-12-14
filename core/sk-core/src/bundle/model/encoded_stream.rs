use crate::bundle::model::BundleCompression;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedStream {
    pub compression: BundleCompression,
    pub payload: Vec<u8>,
    pub uncompressed_len: u32,
}
