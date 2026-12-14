#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BundleEntry {
    pub path: String,
    pub stream_index: u16,
    pub offset: u32,
    pub length: u32,
}
