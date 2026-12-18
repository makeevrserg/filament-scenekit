use godot::builtin::GString;
use godot::classes::Object;
use godot::obj::Gd;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VariantExt};

pub(crate) fn resolve_material_node_property(
    material: &Gd<Object>,
    selector: &GString,
    input_parts: &[String],
) -> Result<Option<String>, ScriptValueError> {
    let index = selector.to_int();
    let nodes = material.read_property("nodes").to_script_array()?;
    let is_outside = index < 0 || index as usize >= nodes.len();
    if is_outside {
        return Ok(None);
    }
    let Some(graph_node) = nodes
        .get(index as usize)
        .and_then(|graph_node| graph_node.to_object())
    else {
        return Ok(None);
    };
    let mut input = input_parts.join("/");
    if !input.starts_with("inputs/") {
        input = format!("inputs/{input}");
    }
    let node_id = graph_node.read_property("id").stringify();
    Ok(Some(format!("nodes/{node_id}/{input}")))
}
