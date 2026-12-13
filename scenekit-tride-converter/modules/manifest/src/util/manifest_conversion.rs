use crate::model::ConversionError;
use serde_json::{Map, Value};

fn find_node_type_replacement(node_type: &str) -> Option<&'static str> {
    match node_type {
        "tride_color" => Some("scenekit_color"),
        "tride_image" => Some("scenekit_image"),
        "tride_gradient_generator" => Some("scenekit_gradient_generator"),
        "tride_gradient" => Some("scenekit_gradient"),
        "tride_range" => Some("scenekit_range"),
        "tride_color_correction" => Some("scenekit_color_correction"),
        "tride_noise" => Some("scenekit_noise"),
        "tride_transform" => Some("scenekit_transform"),
        _ => None,
    }
}

fn convert_material_node(node: &mut Value) {
    let Some(node_object) = node.as_object_mut() else {
        return;
    };
    let Some(type_value) = node_object.get_mut("type") else {
        return;
    };
    let Some(node_type) = type_value.as_str() else {
        return;
    };
    let Some(replacement) = find_node_type_replacement(node_type) else {
        return;
    };
    *type_value = Value::String(replacement.to_owned());
}

fn convert_material_override(material: &mut Value) {
    let Some(material_object) = material.as_object_mut() else {
        return;
    };
    let Some(nodes_value) = material_object.get_mut("nodes") else {
        return;
    };
    let Some(nodes) = nodes_value.as_object_mut() else {
        return;
    };
    for node in nodes.values_mut() {
        convert_material_node(node);
    }
}

fn convert_runtime_version(root: &mut Map<String, Value>) {
    let Some(runtime_version) = root.remove("trideRuntimeVersion") else {
        return;
    };
    if !root.contains_key("scenekitRuntimeVersion") {
        root.insert("scenekitRuntimeVersion".to_owned(), runtime_version);
    }
}

pub fn convert_manifest_value(manifest: &mut Value) {
    let Some(root) = manifest.as_object_mut() else {
        return;
    };
    convert_runtime_version(root);
    let Some(materials_value) = root.get_mut("materialOverrides") else {
        return;
    };
    let Some(materials) = materials_value.as_array_mut() else {
        return;
    };
    for material in materials {
        convert_material_override(material);
    }
}

pub fn convert_manifest_json(raw: &str) -> Result<String, ConversionError> {
    let parsed = serde_json::from_str::<Value>(raw);
    let mut manifest = parsed.map_err(|source| ConversionError::ParseManifest {
        source: Box::new(source),
    })?;
    convert_manifest_value(&mut manifest);
    serde_json::to_string(&manifest).map_err(|source| ConversionError::SerializeManifest {
        source: Box::new(source),
    })
}
