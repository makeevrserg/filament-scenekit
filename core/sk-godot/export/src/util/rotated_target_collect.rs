use godot::builtin::VarDictionary;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{VarDictionaryExt, VariantExt};
use std::collections::HashSet;

pub(crate) fn collect_rotated_targets(
    object: &VarDictionary,
    animated: &mut HashSet<String>,
) -> Result<(), ScriptValueError> {
    for channel in object
        .read_entry("channels")?
        .to_script_array()?
        .iter_shared()
    {
        let property = channel
            .to_script_dictionary()?
            .read_entry("property")?
            .stringify();
        if property.begins_with("rotation") {
            let target = object.read_entry("target")?.stringify();
            animated.insert(target.trim_prefix("/node/").to_string());
        }
    }
    Ok(())
}
