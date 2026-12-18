use godot::classes::{Node, Object};
use godot::obj::Gd;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VariantExt};
use std::collections::HashSet;
use std::iter;

pub(crate) fn collect_mesh_materials(mesh: &Gd<Node>) -> Result<Vec<Gd<Object>>, ScriptValueError> {
    let primary = mesh.read_property("material");
    let surface_materials = mesh.read_property("surface_materials").to_script_array()?;
    let mut seen = HashSet::new();
    let mut materials = Vec::new();
    for candidate in iter::once(primary).chain(surface_materials.iter_shared()) {
        let Some(material) = candidate.to_object() else {
            continue;
        };
        if seen.insert(material.instance_id()) {
            materials.push(material);
        }
    }
    Ok(materials)
}
