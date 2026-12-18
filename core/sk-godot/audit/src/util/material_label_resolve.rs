use godot::builtin::GString;
use godot::classes::{Node, Object};
use godot::obj::Gd;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VariantExt};

pub(crate) fn resolve_material_label(
    owner: &Gd<Node>,
    material: &Gd<Object>,
) -> Result<GString, ScriptValueError> {
    let resource_name = material.read_property("resource_name").to_script_string()?;
    if !resource_name.is_empty() {
        return Ok(GString::from(&resource_name));
    }
    let material_id = material.read_property("material_id").to_script_string()?;
    if !material_id.is_empty() {
        return Ok(GString::from(&material_id));
    }
    Ok(GString::from(&owner.get_name()))
}
