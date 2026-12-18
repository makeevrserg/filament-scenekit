use godot::builtin::{PackedInt32Array, PackedVector3Array, Vector2i};
use godot::classes::mesh::ArrayType;
use godot::classes::{Mesh, Node, Object};
use godot::obj::{EngineEnum, Gd};
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VariantExt};
use std::ops::Div;

fn estimate_sphere_tris(segments: i64) -> i64 {
    let longitude = segments.max(3);
    let latitude = segments.div(2).max(2);
    longitude * latitude * 2
}

pub(crate) fn estimate_sphere_verts(segments: i64) -> i64 {
    let longitude = segments.max(3);
    let latitude = segments.div(2).max(2);
    (longitude + 1) * (latitude + 1)
}

fn count_surface_tris(mesh: &Gd<Mesh>, surface: i32) -> i64 {
    let arrays = mesh.surface_get_arrays(surface);
    let index_slot = ArrayType::INDEX.ord() as usize;
    if arrays.len() <= index_slot {
        return 0;
    }
    let indices = arrays
        .get(index_slot)
        .and_then(|entry| entry.try_to::<PackedInt32Array>().ok())
        .unwrap_or_default();
    if !indices.is_empty() {
        return indices.len() as i64 / 3;
    }
    let vertex_slot = ArrayType::VERTEX.ord() as usize;
    let vertices = arrays
        .get(vertex_slot)
        .map(|entry| entry.try_to::<PackedVector3Array>());
    match vertices {
        Some(Ok(vertices)) => vertices.len() as i64 / 3,
        _ => 0,
    }
}

fn count_imported_tris(imported: &Gd<Object>) -> i64 {
    let Ok(mesh) = imported.read_property("mesh").try_to::<Gd<Mesh>>() else {
        return 0;
    };
    (0..mesh.get_surface_count())
        .map(|surface| count_surface_tris(&mesh, surface))
        .sum()
}

pub(crate) fn estimate_mesh_tris(mesh: &Gd<Node>) -> Result<i64, ScriptValueError> {
    let datablock = mesh.read_property("datablock");
    let Some(datablock_object) = datablock.to_object() else {
        return Ok(0);
    };
    if datablock_object.is_sk_class("SKSphere") {
        let segments = datablock_object.read_property("segments").to_script_int()?;
        return Ok(estimate_sphere_tris(segments));
    }
    if datablock_object.is_sk_class("SKPlane") {
        let segments_value = datablock_object.read_property("segments");
        let segments_result = segments_value.try_to::<Vector2i>();
        let segments = segments_result.map_err(|_| ScriptValueError::Convert {
            expected: "Vector2i",
            found: segments_value.get_type(),
        })?;
        let columns = i64::from(segments.x).max(1);
        let rows = i64::from(segments.y).max(1);
        return Ok(columns * rows * 2);
    }
    if datablock_object.is_sk_class("SKImportedMesh") {
        return Ok(count_imported_tris(&datablock_object));
    }
    Ok(0)
}
