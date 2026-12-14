#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MeshData {
    pub vertex_count: u32,
    pub positions: Vec<u8>,
    pub normals: Vec<u8>,
    pub tangents: Vec<u8>,
    pub uvs: Vec<u8>,
    pub colors: Vec<u8>,
    pub indices: Vec<u8>,
    pub bounds: Vec<f32>,
}
