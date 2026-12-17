use crate::model::ScriptValueError;
use crate::util::{ObjectExt, VariantExt};
use godot::builtin::Variant;
use godot::classes::{Object, ProjectSettings, ResourceLoader, Script};
use godot::obj::{Gd, Singleton};

pub(crate) fn find_global_script(class_name: &str) -> Option<Gd<Script>> {
    let classes = ProjectSettings::singleton().get_global_class_list();
    let entry = classes.iter_shared().find(|entry| {
        entry
            .get("class")
            .is_some_and(|name| name.stringify() == class_name)
    })?;
    let path = entry.get("path")?.stringify();
    let resource = ResourceLoader::singleton().load(&path)?;
    resource.try_cast::<Script>().ok()
}

pub(crate) fn call_global_static(
    class_name: &str,
    method: &str,
    arguments: &[Variant],
) -> Result<Variant, ScriptValueError> {
    let script = find_global_script(class_name).ok_or_else(|| ScriptValueError::MissingClass {
        class_name: class_name.to_owned(),
    })?;
    script.call_script_method(method, arguments)
}

pub(crate) fn create_global_instance(class_name: &str) -> Result<Gd<Object>, ScriptValueError> {
    let instance = call_global_static(class_name, "new", &[])?;
    instance
        .to_object()
        .ok_or_else(|| ScriptValueError::MissingClass {
            class_name: class_name.to_owned(),
        })
}
