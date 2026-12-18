use godot::builtin::{
    Color, GString, NodePath, PackedFloat32Array, PackedFloat64Array, VarArray, Variant,
    VariantType, Vector3, Vector3i,
};
use godot::meta::ToGodot;
use sk_godot_scriptvalue::util::VariantExt;

fn read_float_components(value: &Variant) -> Option<Vec<f64>> {
    match value.get_type() {
        VariantType::ARRAY => {
            let items = value.try_to::<VarArray>().ok()?;
            items
                .iter_shared()
                .map(|item| item.to_script_float().ok())
                .collect()
        }
        VariantType::PACKED_FLOAT32_ARRAY => {
            let items = value.try_to::<PackedFloat32Array>().ok()?;
            Some(
                items
                    .as_slice()
                    .iter()
                    .map(|item| f64::from(*item))
                    .collect(),
            )
        }
        VariantType::PACKED_FLOAT64_ARRAY => {
            let items = value.try_to::<PackedFloat64Array>().ok()?;
            Some(items.as_slice().to_vec())
        }
        _ => None,
    }
}

fn coerce_vector3(value: &Variant) -> Option<Variant> {
    if value.get_type() == VariantType::VECTOR3I {
        let source = value.try_to::<Vector3i>().ok()?;
        let converted = Vector3::new(source.x as f32, source.y as f32, source.z as f32);
        return Some(converted.to_variant());
    }
    let parts = read_float_components(value)?;
    let [x, y, z, ..] = parts.as_slice() else {
        return None;
    };
    Some(Vector3::new(*x as f32, *y as f32, *z as f32).to_variant())
}

fn coerce_vector3i(value: &Variant) -> Option<Variant> {
    if value.get_type() == VariantType::VECTOR3 {
        let source = value.try_to::<Vector3>().ok()?;
        let converted = Vector3i::new(source.x as i32, source.y as i32, source.z as i32);
        return Some(converted.to_variant());
    }
    if value.get_type() != VariantType::ARRAY {
        return None;
    }
    let parts = read_float_components(value)?;
    let [x, y, z, ..] = parts.as_slice() else {
        return None;
    };
    Some(Vector3i::new(*x as i32, *y as i32, *z as i32).to_variant())
}

fn coerce_color(value: &Variant) -> Option<Variant> {
    let parts = read_float_components(value)?;
    let [red, green, blue, rest @ ..] = parts.as_slice() else {
        return None;
    };
    let alpha = rest.first().copied().unwrap_or(1.0);
    let color = Color::from_rgba(*red as f32, *green as f32, *blue as f32, alpha as f32);
    Some(color.to_variant())
}

pub(crate) fn coerce_param_value(kind: VariantType, value: Variant) -> Variant {
    let actual = value.get_type();
    if actual == kind {
        return value;
    }
    let is_int = actual == VariantType::INT;
    let is_float = actual == VariantType::FLOAT;
    let is_bool = actual == VariantType::BOOL;
    let is_number_like = is_int || is_float || is_bool;
    let converted = match kind {
        VariantType::FLOAT if is_number_like => {
            value.to_script_float().ok().map(|number| number.to_variant())
        }
        VariantType::INT if is_number_like && actual != VariantType::INT => {
            value.to_script_int().ok().map(|integer| integer.to_variant())
        }
        VariantType::BOOL if actual == VariantType::INT || actual == VariantType::FLOAT => {
            Some(value.booleanize().to_variant())
        }
        VariantType::VECTOR3 => coerce_vector3(&value),
        VariantType::VECTOR3I => coerce_vector3i(&value),
        VariantType::COLOR => coerce_color(&value),
        VariantType::STRING if actual == VariantType::STRING_NAME => {
            Some(GString::from(&value.stringify().to_string()).to_variant())
        }
        VariantType::NODE_PATH
            if actual == VariantType::STRING || actual == VariantType::STRING_NAME =>
        {
            Some(NodePath::from(&value.stringify().to_string()).to_variant())
        }
        _ => None,
    };
    converted.unwrap_or(value)
}
