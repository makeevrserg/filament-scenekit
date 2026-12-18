use godot::builtin::{
    GString, PackedByteArray, PackedColorArray, PackedFloat32Array, PackedInt32Array,
    PackedVector2Array, PackedVector3Array, VarArray, VarDictionary, Variant, VariantType, vdict,
};
use godot::classes::mesh::ArrayType;
use godot::obj::EngineEnum;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::VarArrayExt;

fn read_positions(arrays: &VarArray) -> Result<PackedVector3Array, ScriptValueError> {
    let positions = arrays.read_element(ArrayType::VERTEX.ord() as usize)?;
    let Ok(vertices) = positions.try_to::<PackedVector3Array>() else {
        return Err(ScriptValueError::Convert {
            expected: "PackedVector3Array",
            found: positions.get_type(),
        });
    };
    Ok(vertices)
}

fn append_attribute(
    bytes: &mut PackedByteArray,
    kind: &str,
    element: &str,
    count: usize,
    data: &PackedByteArray,
    uri: &GString,
    semantic_set: Option<i64>,
) -> VarDictionary {
    let offset = bytes.len() as i64;
    bytes.extend_array(data);
    let mut semantic = vdict! { "kind" => kind };
    if let Some(set) = semantic_set {
        semantic.set("set", set);
    }
    let location = vdict! {
        "uri" => uri,
        "byteOffset" => offset,
        "byteLength" => data.len() as i64,
    };
    vdict! {
        "semantic" => &semantic,
        "componentType" => "f32",
        "elementType" => element,
        "count" => count as i64,
        "data" => &location,
    }
}

fn find_vector3_array(value: &Variant) -> Option<PackedVector3Array> {
    if value.get_type() != VariantType::PACKED_VECTOR3_ARRAY {
        return None;
    }
    value.try_to::<PackedVector3Array>().ok()
}

fn find_vector2_array(value: &Variant) -> Option<PackedVector2Array> {
    if value.get_type() != VariantType::PACKED_VECTOR2_ARRAY {
        return None;
    }
    value.try_to::<PackedVector2Array>().ok()
}

fn find_color_array(value: &Variant) -> Option<PackedColorArray> {
    if value.get_type() != VariantType::PACKED_COLOR_ARRAY {
        return None;
    }
    value.try_to::<PackedColorArray>().ok()
}

fn build_color_floats(colors: &PackedColorArray) -> PackedFloat32Array {
    let mut floats = PackedFloat32Array::new();
    for color in colors.as_slice() {
        floats.push(color.r);
        floats.push(color.g);
        floats.push(color.b);
        floats.push(color.a);
    }
    floats
}

fn find_attribute_bytes(
    arrays: &VarArray,
    slot: ArrayType,
    count: usize,
) -> Result<Option<PackedByteArray>, ScriptValueError> {
    let value = arrays.read_element(slot.ord() as usize)?;
    let bytes = match slot {
        ArrayType::NORMAL => find_vector3_array(&value)
            .filter(|normals| normals.len() == count)
            .map(|normals| normals.to_byte_array()),
        ArrayType::TEX_UV => find_vector2_array(&value)
            .filter(|uvs| uvs.len() == count)
            .map(|uvs| uvs.to_byte_array()),
        _ => find_color_array(&value)
            .filter(|colors| colors.len() == count)
            .map(|colors| build_color_floats(&colors).to_byte_array()),
    };
    Ok(bytes)
}

fn build_index_array(indices: &Variant, count: usize) -> PackedInt32Array {
    if indices.get_type() == VariantType::PACKED_INT32_ARRAY {
        let given = indices.try_to::<PackedInt32Array>().unwrap_or_default();
        if !given.is_empty() {
            return given;
        }
    }
    let mut generated = PackedInt32Array::new();
    for index in 0..count {
        generated.push(index as i32);
    }
    generated
}

fn append_indices(
    bytes: &mut PackedByteArray,
    indices: &Variant,
    count: usize,
    uri: &GString,
) -> VarDictionary {
    let index_array = build_index_array(indices, count);
    let offset = bytes.len() as i64;
    let index_bytes = index_array.to_byte_array();
    bytes.extend_array(&index_bytes);
    let data = vdict! {
        "uri" => uri,
        "byteOffset" => offset,
        "byteLength" => index_bytes.len() as i64,
    };
    vdict! {
        "componentType" => "u32",
        "count" => index_array.len() as i64,
        "data" => &data,
    }
}

pub(crate) fn build_surface_primitive(
    arrays: &VarArray,
    uri: &GString,
    bytes: &mut PackedByteArray,
) -> Result<VarDictionary, ScriptValueError> {
    let positions = read_positions(arrays)?;
    let count = positions.len();
    let mut attributes = VarArray::new();
    let position_bytes = positions.to_byte_array();
    attributes.push(&append_attribute(
        bytes,
        "position",
        "vec3",
        count,
        &position_bytes,
        uri,
        None,
    ));
    let normals = find_attribute_bytes(arrays, ArrayType::NORMAL, count)?;
    if let Some(normal_bytes) = normals {
        attributes.push(&append_attribute(
            bytes,
            "normal",
            "vec3",
            count,
            &normal_bytes,
            uri,
            None,
        ));
    }
    let uvs = find_attribute_bytes(arrays, ArrayType::TEX_UV, count)?;
    if let Some(uv_bytes) = uvs {
        attributes.push(&append_attribute(
            bytes,
            "texCoord",
            "vec2",
            count,
            &uv_bytes,
            uri,
            Some(0),
        ));
    }
    let colors = find_attribute_bytes(arrays, ArrayType::COLOR, count)?;
    if let Some(color_bytes) = colors {
        attributes.push(&append_attribute(
            bytes,
            "color",
            "vec4",
            count,
            &color_bytes,
            uri,
            Some(0),
        ));
    }
    let indices = arrays.read_element(ArrayType::INDEX.ord() as usize)?;
    let index_entry = append_indices(bytes, &indices, count, uri);
    Ok(vdict! {
        "topology" => "triangles",
        "attributes" => &attributes,
        "indices" => &index_entry,
    })
}
