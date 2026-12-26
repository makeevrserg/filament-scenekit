use crate::resource::SkBinding;
use godot::builtin::{Array, VarDictionary};
use godot::meta::ToGodot;
use godot::obj::Gd;
use std::collections::HashSet;

fn collect_known_bindings(
    bindings: &Array<Option<Gd<SkBinding>>>,
    values: &mut VarDictionary,
) -> HashSet<String> {
    let mut known = HashSet::new();
    for binding in bindings.iter_shared().flatten() {
        let bound = binding.bind();
        let id = bound.read_id();
        if id.is_empty() || bound.read_kind() == "trigger" {
            continue;
        }
        let key = id.to_variant();
        if !values.contains_key(&key) {
            values.set(&key, &bound.build_initial_value());
        }
        known.insert(id.to_string());
    }
    known
}

pub fn seed_binding_values(
    bindings: &Array<Option<Gd<SkBinding>>>,
    values: &mut VarDictionary,
) {
    let known = collect_known_bindings(bindings, values);
    for key in values.keys_array().iter_shared() {
        if !known.contains(&key.stringify().to_string()) {
            values.remove(&key);
        }
    }
}
