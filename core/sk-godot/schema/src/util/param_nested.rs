use crate::model::{ParamEntry, ParamSchema};
use godot::builtin::{Callable, GString, VarDictionary, Variant, VariantType};
use godot::meta::ToGodot;
use sk_godot_manifest::util::{convert_json_value, put_path_value};

fn resolve_entry_value(
    entry: &ParamEntry,
    values: &VarDictionary,
    only_set: bool,
) -> Option<Variant> {
    let key = GString::from(&entry.name).to_variant();
    let stored = values.get(&key);
    if only_set && stored.is_none() {
        return None;
    }
    let value = stored.or_else(|| entry.default.to_param_variant())?;
    (!value.is_nil()).then_some(value)
}

pub fn build_nested_params(
    schema: &ParamSchema,
    values: &VarDictionary,
    resolve: Option<&Callable>,
    only_set: bool,
) -> VarDictionary {
    let out = VarDictionary::new();
    for entry in schema.entries() {
        let Some(mut value) = resolve_entry_value(entry, values, only_set) else {
            continue;
        };
        if entry.kind == VariantType::NODE_PATH {
            if let Some(resolver) = resolve.filter(|resolver| resolver.is_valid()) {
                value = resolver.call(&[value]);
            }
            if value.is_nil() || value.stringify().is_empty() {
                continue;
            }
        } else if entry.kind == VariantType::OBJECT {
            continue;
        }
        put_path_value(&out, &entry.path, convert_json_value(&value));
    }
    out
}
