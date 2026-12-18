use godot::builtin::{
    Color, GString, NodePath, PackedFloat32Array, PackedFloat64Array, PackedInt32Array,
    PackedStringArray, StringName, VarArray, VarDictionary, Variant, VariantType, Vector2,
    Vector2i, Vector3, Vector3i,
};
use godot::meta::ToGodot;

fn build_array<T: ToGodot>(items: impl IntoIterator<Item = T>) -> Variant {
    let mut array = VarArray::new();
    for item in items {
        array.push(&item.to_variant());
    }
    array.to_variant()
}

fn convert_with<T: godot::meta::FromGodot>(
    value: &Variant,
    convert: impl FnOnce(T) -> Variant,
) -> Variant {
    value.try_to::<T>().map_or_else(|_| value.clone(), convert)
}

pub fn convert_json_value(value: &Variant) -> Variant {
    match value.get_type() {
        VariantType::VECTOR2 => convert_with(value, |vector: Vector2| {
            build_array([f64::from(vector.x), f64::from(vector.y)])
        }),
        VariantType::VECTOR2I => convert_with(value, |vector: Vector2i| {
            build_array([i64::from(vector.x), i64::from(vector.y)])
        }),
        VariantType::VECTOR3 => convert_with(value, |vector: Vector3| {
            build_array([f64::from(vector.x), f64::from(vector.y), f64::from(vector.z)])
        }),
        VariantType::VECTOR3I => convert_with(value, |vector: Vector3i| {
            build_array([i64::from(vector.x), i64::from(vector.y), i64::from(vector.z)])
        }),
        VariantType::COLOR => convert_with(value, |color: Color| {
            build_array([f64::from(color.r), f64::from(color.g), f64::from(color.b)])
        }),
        VariantType::PACKED_STRING_ARRAY => convert_with(value, |items: PackedStringArray| {
            build_array(items.as_slice().iter().cloned())
        }),
        VariantType::PACKED_FLOAT32_ARRAY => convert_with(value, |items: PackedFloat32Array| {
            build_array(items.as_slice().iter().map(|item| f64::from(*item)))
        }),
        VariantType::PACKED_FLOAT64_ARRAY => convert_with(value, |items: PackedFloat64Array| {
            build_array(items.as_slice().iter().copied())
        }),
        VariantType::PACKED_INT32_ARRAY => convert_with(value, |items: PackedInt32Array| {
            build_array(items.as_slice().iter().map(|item| i64::from(*item)))
        }),
        VariantType::STRING_NAME => convert_with(value, |name: StringName| {
            GString::from(&name.to_string()).to_variant()
        }),
        VariantType::NODE_PATH => convert_with(value, |path: NodePath| {
            GString::from(&path.to_string()).to_variant()
        }),
        _ => value.clone(),
    }
}

pub fn put_path_value(root: &VarDictionary, path: &str, value: Variant) {
    let mut parts: Vec<&str> = path.split('/').collect();
    let Some(last) = parts.pop() else {
        return;
    };
    let mut at = root.clone();
    for key in parts {
        let key_variant = GString::from(key).to_variant();
        let existing = at
            .get(&key_variant)
            .and_then(|item| item.try_to::<VarDictionary>().ok());
        at = existing.unwrap_or_else(|| {
            let fresh = VarDictionary::new();
            at.set(&key_variant, &fresh.to_variant());
            fresh
        });
    }
    at.set(&GString::from(last).to_variant(), &value);
}
