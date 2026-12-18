use crate::model::ParamSchema;
use crate::util::coerce_param_value;
use godot::builtin::{GString, StringName, VarDictionary, Variant};
use godot::meta::ToGodot;
use godot::register::info::PropertyUsageFlags;
use godot::register::info::{PropertyHintInfo, PropertyInfo};

pub const INPUT_PREFIX: &str = "inputs/";

pub fn strip_prefix<'a>(prefix: &str, key: &'a str) -> &'a str {
    if prefix.is_empty() {
        return key;
    }
    key.strip_prefix(prefix).unwrap_or(key)
}

pub fn read_param(
    values: &VarDictionary,
    schema: &ParamSchema,
    key: &str,
) -> Option<Variant> {
    if let Some(stored) = values.get(&GString::from(key).to_variant()) {
        return Some(stored);
    }
    schema.find_default(key)
}

pub fn assign_param(
    values: &mut VarDictionary,
    all: &ParamSchema,
    key: &str,
    value: Variant,
) -> bool {
    let Some(entry) = all.find_entry(key) else {
        return false;
    };
    let coerced = coerce_param_value(entry.kind, value);
    values.set(&GString::from(key).to_variant(), &coerced);
    true
}

pub fn build_param_properties(
    schema: &ParamSchema,
    values: &VarDictionary,
    store_defaults: bool,
    prefix: &str,
) -> Vec<PropertyInfo> {
    schema
        .entries()
        .iter()
        .map(|entry| {
            let is_stored = values.contains_key(&GString::from(&entry.name).to_variant());
            let usage = if store_defaults || is_stored {
                PropertyUsageFlags::EDITOR | PropertyUsageFlags::STORAGE
            } else {
                PropertyUsageFlags::EDITOR
            };
            PropertyInfo {
                variant_type: entry.kind,
                class_name: StringName::default(),
                property_name: StringName::from(&format!("{prefix}{}", entry.name)),
                hint_info: PropertyHintInfo {
                    hint: entry.hint,
                    hint_string: GString::from(&entry.hint_string),
                },
                usage,
            }
        })
        .collect()
}
