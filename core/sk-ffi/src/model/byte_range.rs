#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Record)]
pub struct ByteRange {
    pub offset: u32,
    pub length: u32,
}
