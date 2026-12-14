#[derive(Debug, Clone, PartialEq)]
pub struct MeshBuffers {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub tangents: Vec<i16>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
}
