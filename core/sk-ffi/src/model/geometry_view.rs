use crate::model::{ByteRange, GeometryGroup};

#[derive(Debug, Clone, PartialEq, Eq, Hash, uniffi::Record)]
pub struct GeometryView {
    pub epoch: u64,
    pub lines: bool,
    pub address: u64,
    pub length: u32,
    pub positions: ByteRange,
    pub normals: ByteRange,
    pub uvs: ByteRange,
    pub flow: ByteRange,
    pub indices: ByteRange,
    pub groups: Vec<GeometryGroup>,
}
