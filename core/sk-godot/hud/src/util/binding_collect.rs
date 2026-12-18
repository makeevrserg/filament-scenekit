use crate::model::BindingInfo;
use godot::builtin::{GString, PackedStringArray, Variant};
use godot::classes::Object;
use godot::obj::Gd;
use sk_godot_scriptvalue::util::GdExt;

pub fn collect_binding_infos(objects: impl Iterator<Item = Gd<Object>>) -> Vec<BindingInfo> {
    objects
        .filter_map(|object| {
            let id = object.read_property("id").stringify().to_string();
            if id.is_empty() {
                return None;
            }
            let kind = object.read_property("kind").stringify().to_string();
            Some(BindingInfo { object, id, kind })
        })
        .collect()
}

pub fn read_binding_options(binding: &BindingInfo) -> Vec<String> {
    binding
        .object
        .read_property("options")
        .try_to_relaxed::<PackedStringArray>()
        .map(|options| options.as_slice().iter().map(GString::to_string).collect())
        .unwrap_or_default()
}

pub fn read_binding_initial(binding: &BindingInfo) -> Variant {
    binding
        .object
        .call_script_method("initial_value", &[])
        .unwrap_or_default()
}
