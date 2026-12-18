use crate::model::LegacyValue;
use crate::util::{build_typed_manifest, parse_legacy_value};
use godot::builtin::{GString, VarDictionary, Variant};
use godot::register::{GodotClass, godot_api};

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted, rename = SKTypedValue)]
pub struct SkTypedValue;

#[godot_api]
impl SkTypedValue {
    #[func]
    pub(crate) fn manifest(kind: GString, number: f64, flag: bool, text: GString) -> VarDictionary {
        build_typed_manifest(&kind.to_string(), number, flag, &text.to_string())
    }

    #[func]
    pub(crate) fn legacy_kind(value: Variant) -> GString {
        let kind = match parse_legacy_value(&value) {
            LegacyValue::Flag(_) => "bool",
            LegacyValue::Number(_) => "number",
            LegacyValue::Text(_) => "enum",
        };
        GString::from(kind)
    }
}
