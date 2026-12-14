use crate::model::ByteRange;

#[derive(Debug, Clone, PartialEq, Eq, Hash, uniffi::Record)]
pub struct DeformedMeshView {
    pub address: u64,
    pub length: u32,
    pub positions: ByteRange,
    pub normals: ByteRange,
    pub tangents: ByteRange,
}
