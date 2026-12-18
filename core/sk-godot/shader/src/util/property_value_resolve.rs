use godot::builtin::{PackedFloat32Array, VarDictionary, Variant, VariantType, Vector3, Vector4};
use godot::meta::ToGodot;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{VarDictionaryExt, VariantExt};

pub(crate) fn resolve_property_value(
    info: &VarDictionary,
    value: &Variant,
) -> Result<Option<Variant>, ScriptValueError> {
    let uniform_type = info.read_entry("type")?;
    if value.get_type() == VariantType::PACKED_FLOAT32_ARRAY {
        let conversion = value.try_to::<PackedFloat32Array>();
        let array = conversion.map_err(|_| ScriptValueError::Convert {
            expected: "PackedFloat32Array",
            found: value.get_type(),
        })?;
        let is_vec3 = uniform_type.compare_text("vec3")?;
        let is_vec4 = uniform_type.compare_text("vec4")?;
        let converted = match array.as_slice() {
            [x, y, z, ..] if is_vec3 => Some(Vector3::new(*x, *y, *z).to_variant()),
            [x, y, z, rest @ ..] if is_vec4 => {
                let w = rest.first().copied().unwrap_or(1.0);
                Some(Vector4::new(*x, *y, *z, w).to_variant())
            }
            _ => None,
        };
        return Ok(converted);
    }
    if uniform_type.compare_text("float")? {
        return Ok(Some(value.to_script_float()?.to_variant()));
    }
    let is_vector = uniform_type.compare_text("vec3")? || uniform_type.compare_text("vec4")?;
    if is_vector {
        return Ok(None);
    }
    Ok(Some(value.clone()))
}
