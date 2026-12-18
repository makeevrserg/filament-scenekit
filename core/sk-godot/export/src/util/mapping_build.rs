use godot::builtin::{GString, VarDictionary, vdict};

pub(crate) fn build_mapping(target: &str, property: &str) -> VarDictionary {
    vdict! { "target" => &GString::from(target), "property" => &GString::from(property) }
}
