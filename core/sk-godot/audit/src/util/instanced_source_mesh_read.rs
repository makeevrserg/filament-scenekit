use crate::model::AuditSceneContext;
use godot::classes::Node;
use godot::obj::Gd;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VariantExt};

pub(crate) fn read_instanced_source_mesh(
    mesh: &Gd<Node>,
    context: &AuditSceneContext,
) -> Result<bool, ScriptValueError> {
    if context.cloner_source_meshes.contains(&mesh.instance_id()) {
        return Ok(true);
    }
    let Some(datablock) = mesh.read_property("datablock").to_object() else {
        return Ok(false);
    };
    let uid = datablock.read_property("uid").to_script_string()?;
    Ok(!uid.is_empty() && context.lsystem_module_datablocks.contains(&uid))
}
