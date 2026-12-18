use godot::builtin::{Array, VarArray, Variant};
use godot::classes::Object;
use godot::meta::Element;
use godot::obj::{Gd, Inherits};
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::GdExt;

pub(crate) fn collect_manifests<T: Inherits<Object>>(
    items: &Array<Option<Gd<T>>>,
    arguments: &[Variant],
) -> Result<VarArray, ScriptValueError>
where
    Option<Gd<T>>: Element,
{
    let mut manifests = VarArray::new();
    for item in items.iter_shared().flatten() {
        manifests.push(&item.call_script_method("manifest", arguments)?);
    }
    Ok(manifests)
}
