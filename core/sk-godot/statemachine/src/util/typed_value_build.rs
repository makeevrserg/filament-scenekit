use crate::model::LegacyValue;
use godot::builtin::{VarDictionary, Variant, VariantType};

pub(crate) fn parse_legacy_value(value: &Variant) -> LegacyValue {
    match value.get_type() {
        VariantType::BOOL => LegacyValue::Flag(value.booleanize()),
        VariantType::INT | VariantType::FLOAT => {
            LegacyValue::Number(value.try_to::<f64>().unwrap_or_default())
        }
        _ => LegacyValue::Text(value.stringify().to_string()),
    }
}

pub(crate) fn build_typed_manifest(
    kind: &str,
    number: f64,
    flag: bool,
    text: &str,
) -> VarDictionary {
    let mut out = VarDictionary::new();
    match kind {
        "bool" => {
            out.set("kind", "bool");
            out.set("value", flag);
        }
        "enum" => {
            out.set("kind", "enum");
            out.set("value", text);
        }
        _ => {
            out.set("kind", "number");
            out.set("value", number);
        }
    }
    out
}
