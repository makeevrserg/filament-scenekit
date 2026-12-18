use crate::model::FindingSeverity;
use crate::util::build_finding;
use godot::builtin::{GString, VarDictionary};
use godot::classes::{Node, Object};
use godot::obj::Gd;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VariantExt};

pub(crate) fn build_render_toggle(
    scene: &Gd<Node>,
    render: &Gd<Object>,
    property: &str,
    severity: FindingSeverity,
    code: &str,
    message: &str,
    hint: &str,
) -> Result<Option<VarDictionary>, ScriptValueError> {
    if !render.read_property(property).to_script_bool()? {
        return Ok(None);
    }
    let finding = build_finding(
        severity,
        scene,
        code,
        GString::from(message),
        GString::from(hint),
    );
    Ok(Some(finding))
}
