use crate::util::insert_entry;
use godot::builtin::{
    PackedInt32Array, PackedVector2Array, PackedVector3Array, VarDictionary, Vector2, Vector3,
};
use sk_core::procedural::model::MeshBuffers;

pub(crate) fn decode_le_floats(bytes: &[u8]) -> Vec<f32> {
    let (chunks, _) = bytes.as_chunks::<4>();
    chunks.iter().copied().map(f32::from_le_bytes).collect()
}

pub(crate) fn pack_multimesh_transforms(bytes: &[u8]) -> Vec<f32> {
    let transforms = decode_le_floats(bytes);
    let (matrices, _) = transforms.as_chunks::<16>();
    matrices
        .iter()
        .flat_map(|matrix| {
            [
                matrix[0], matrix[4], matrix[8], matrix[12], matrix[1], matrix[5], matrix[9],
                matrix[13], matrix[2], matrix[6], matrix[10], matrix[14],
            ]
        })
        .collect()
}

fn build_vector3_array(flat: &[f32]) -> PackedVector3Array {
    let (chunks, _) = flat.as_chunks::<3>();
    let vectors: Vec<Vector3> = chunks
        .iter()
        .map(|chunk| Vector3::new(chunk[0], chunk[1], chunk[2]))
        .collect();
    PackedVector3Array::from(vectors)
}

fn build_vector2_array(flat: &[f32]) -> PackedVector2Array {
    let (chunks, _) = flat.as_chunks::<2>();
    let vectors: Vec<Vector2> = chunks
        .iter()
        .map(|chunk| Vector2::new(chunk[0], chunk[1]))
        .collect();
    PackedVector2Array::from(vectors)
}

fn build_mesh_indices(indices: &[u32]) -> PackedInt32Array {
    let (triangles, _) = indices.as_chunks::<3>();
    let values: Vec<i32> = triangles
        .iter()
        .flat_map(|triangle| [triangle[0] as i32, triangle[2] as i32, triangle[1] as i32])
        .collect();
    PackedInt32Array::from(values)
}

pub(crate) fn build_mesh_dictionary(mesh: MeshBuffers) -> VarDictionary {
    let mut out = VarDictionary::new();
    insert_entry(&mut out, "positions", build_vector3_array(&mesh.positions));
    insert_entry(&mut out, "normals", build_vector3_array(&mesh.normals));
    insert_entry(&mut out, "uvs", build_vector2_array(&mesh.uvs));
    insert_entry(&mut out, "indices", build_mesh_indices(&mesh.indices));
    out
}
