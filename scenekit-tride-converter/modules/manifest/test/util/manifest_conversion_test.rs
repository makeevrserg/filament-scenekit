use crate::model::ConversionError;
use crate::util::{convert_manifest_json, convert_manifest_value};
use serde_json::{Value, json};
use std::error::Error;

fn build_material_overrides(prefix: &str) -> Value {
    json!([
        {
            "materialName": "hero",
            "nodes": {
                "color": {
                    "type": format!("{prefix}_color"),
                    "inputs": { "rgba": [1.0, 0.5, 0.25, 1.0] }
                },
                "image": {
                    "type": format!("{prefix}_image"),
                    "inputs": { "asset": "albedo.png" }
                },
                "gradient_generator": { "type": format!("{prefix}_gradient_generator") },
                "gradient": { "type": format!("{prefix}_gradient") },
                "range": {
                    "type": format!("{prefix}_range"),
                    "inputs": { "min": 0.0, "max": 1.0 }
                },
                "color_correction": { "type": format!("{prefix}_color_correction") },
                "noise": {
                    "type": format!("{prefix}_noise"),
                    "inputs": { "scale": 4.0 }
                },
                "transform": { "type": format!("{prefix}_transform") },
                "mix": {
                    "type": "mix",
                    "inputs": { "factor": 0.5 }
                }
            },
            "links": [
                { "from": "color", "to": "mix", "input": "a" },
                { "from": "image", "to": "mix", "input": "b" }
            ]
        }
    ])
}

#[test]
fn given_all_tride_material_nodes_when_converted_then_renames_every_node_to_scenekit()
-> Result<(), Box<dyn Error>> {
    let input = json!({
        "sceneName": "demo",
        "materialOverrides": build_material_overrides("tride")
    });
    let expected = json!({
        "sceneName": "demo",
        "materialOverrides": build_material_overrides("scenekit")
    });

    let converted_json = convert_manifest_json(&input.to_string())?;
    let actual: Value = serde_json::from_str(&converted_json)?;

    assert_eq!(expected, actual);
    Ok(())
}

#[test]
fn given_tride_runtime_version_when_converted_then_renames_to_scenekit_runtime_version() {
    let mut manifest = json!({
        "trideRuntimeVersion": "1.2.3",
        "sceneName": "demo"
    });
    let expected = json!({
        "scenekitRuntimeVersion": "1.2.3",
        "sceneName": "demo"
    });

    convert_manifest_value(&mut manifest);

    assert_eq!(expected, manifest);
}

#[test]
fn given_existing_scenekit_runtime_version_when_converted_then_preserves_scenekit_value() {
    let mut manifest = json!({
        "trideRuntimeVersion": "1.0.0",
        "scenekitRuntimeVersion": "2.0.0",
        "sceneName": "demo"
    });
    let expected = json!({
        "scenekitRuntimeVersion": "2.0.0",
        "sceneName": "demo"
    });

    convert_manifest_value(&mut manifest);

    assert_eq!(expected, manifest);
}

#[test]
fn given_scenekit_manifest_when_converted_then_remains_unchanged() -> Result<(), Box<dyn Error>> {
    let expected = json!({
        "sceneName": "demo",
        "scenekitRuntimeVersion": "2.0.0",
        "materialOverrides": build_material_overrides("scenekit")
    });

    let converted_json = convert_manifest_json(&expected.to_string())?;
    let actual: Value = serde_json::from_str(&converted_json)?;

    assert_eq!(expected, actual);
    Ok(())
}

#[test]
fn given_invalid_json_when_converted_then_returns_parse_error() {
    let result = convert_manifest_json("{invalid json");

    assert!(matches!(result, Err(ConversionError::ParseManifest { .. })));
}
