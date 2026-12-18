use crate::model::BindingInfo;
use crate::util::{collect_binding_infos, read_binding_initial};
use godot::builtin::{GString, Variant};
use godot::classes::{Node3D, Object};
use godot::meta::ToGodot;
use godot::obj::Gd;
use sk_godot_manifest::util::{read_variant_array, read_variant_dictionary};
use sk_godot_scriptvalue::util::GdExt;

pub fn write_preview_value(scene: &Gd<Node3D>, id: &str, value: Variant) {
    let mut scene = scene.clone();
    scene.call("set_preview_value", &[GString::from(id).to_variant(), value]);
}

pub fn read_preview_value(scene: &Gd<Node3D>, id: &str, default: Variant) -> Variant {
    let raw = scene.read_property("preview_values");
    let values = read_variant_dictionary(&raw).unwrap_or_default();
    values
        .get(&GString::from(id).to_variant())
        .unwrap_or(default)
}

pub fn collect_bindings(scene: &Gd<Node3D>) -> Vec<BindingInfo> {
    let list = read_variant_array(&scene.read_property("bindings")).unwrap_or_default();
    collect_binding_infos(
        list.iter_shared()
            .filter_map(|entry| entry.try_to::<Gd<Object>>().ok()),
    )
}

pub fn reset_bindings(scene: &Gd<Node3D>) {
    for binding in collect_bindings(scene) {
        if binding.kind == "trigger" {
            continue;
        }
        write_preview_value(scene, &binding.id, read_binding_initial(&binding));
    }
}
