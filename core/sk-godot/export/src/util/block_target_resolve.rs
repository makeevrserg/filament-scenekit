use crate::util::{append_component, build_mapping};
use godot::builtin::VarDictionary;
use godot::classes::Node;
use godot::obj::Gd;
use sk_godot_schema::object::SkSchema;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::GdExt;

pub(crate) fn resolve_block_target(
    node: &Gd<Node>,
    kind: &str,
    id: &str,
    subs: &[String],
    component: i64,
) -> Result<VarDictionary, ScriptValueError> {
    let head = subs[0].as_str();
    let prefix = match kind {
        "effector" => "/effectors/",
        "field" => "/fields/",
        "cloner" => "/generators/",
        _ => "/deformers/",
    };
    let mut property = head.to_owned();
    if kind == "field" && head == "remap" && subs.len() >= 2 {
        property = format!("remap/{}", subs[1..].join("/"));
    } else {
        let schema_variant = node.call_script_method("param_schema", &[])?;
        if let Ok(schema) = schema_variant.try_to::<Gd<SkSchema>>() {
            if let Some(path) = schema.bind().find_path(head) {
                property = path;
            }
        }
    }
    Ok(build_mapping(
        &format!("{prefix}{id}"),
        &append_component(&property, component),
    ))
}
