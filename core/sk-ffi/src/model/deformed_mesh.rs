#[derive(Debug, Clone, PartialEq, Eq, Hash, uniffi::Record)]
pub struct DeformedMesh {
    pub positions: Vec<u8>,
    pub normals: Vec<u8>,
}
