use crate::model::MeshData;
use crate::util::encode_floats;
use sk_core::procedural::model::MeshBuffers;

pub(crate) fn build_mesh_data(mut mesh: MeshBuffers, flip_v: bool) -> MeshData {
    if flip_v {
        mesh.flip_v();
    }
    let vertex_count = mesh.positions.len() / 3;
    MeshData {
        vertex_count: vertex_count as u32,
        bounds: mesh.compute_bounds().to_vec(),
        positions: encode_floats(mesh.positions),
        normals: encode_floats(mesh.normals),
        tangents: mesh
            .tangents
            .into_iter()
            .flat_map(i16::to_le_bytes)
            .collect(),
        uvs: encode_floats(mesh.uvs),
        colors: vec![u8::MAX; vertex_count * 4],
        indices: mesh
            .indices
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect(),
    }
}
