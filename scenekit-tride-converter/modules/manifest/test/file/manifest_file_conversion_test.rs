use crate::file::convert_manifest_file;
use crate::model::ConversionError;
use serde_json::{Value, json};
use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process;

fn build_temp_manifest_path(label: &str) -> PathBuf {
    let process_id = process::id();
    let file_name = format!("scenekit-tride-converter-{process_id}-{label}.json");
    env::temp_dir().join(file_name)
}

fn build_tride_manifest() -> Value {
    json!({
        "trideRuntimeVersion": "1.2.3",
        "materialOverrides": [
            {
                "materialName": "hero",
                "nodes": {
                    "color": { "type": "tride_color" },
                    "mix": { "type": "mix" }
                }
            }
        ]
    })
}

fn build_scenekit_manifest() -> Value {
    json!({
        "scenekitRuntimeVersion": "1.2.3",
        "materialOverrides": [
            {
                "materialName": "hero",
                "nodes": {
                    "color": { "type": "scenekit_color" },
                    "mix": { "type": "mix" }
                }
            }
        ]
    })
}

#[test]
fn given_tride_manifest_file_when_converted_in_place_then_rewrites_file_with_scenekit_types()
-> Result<(), Box<dyn Error>> {
    let manifest_path = build_temp_manifest_path("in-place");
    let input_json = build_tride_manifest().to_string();
    fs::write(&manifest_path, input_json)?;

    convert_manifest_file(&manifest_path, &manifest_path)?;

    let rewritten_json = fs::read_to_string(&manifest_path)?;
    let actual: Value = serde_json::from_str(&rewritten_json)?;
    assert_eq!(build_scenekit_manifest(), actual);

    fs::remove_file(&manifest_path)?;
    Ok(())
}

#[test]
fn given_tride_manifest_file_when_converted_to_output_path_then_writes_output_and_keeps_input_unchanged()
-> Result<(), Box<dyn Error>> {
    let input_path = build_temp_manifest_path("separate-input");
    let output_path = build_temp_manifest_path("separate-output");
    let original_input = build_tride_manifest().to_string();
    fs::write(&input_path, &original_input)?;

    convert_manifest_file(&input_path, &output_path)?;

    let remaining_input = fs::read_to_string(&input_path)?;
    let written_output = fs::read_to_string(&output_path)?;
    let actual_output: Value = serde_json::from_str(&written_output)?;
    assert_eq!(original_input, remaining_input);
    assert_eq!(build_scenekit_manifest(), actual_output);

    fs::remove_file(&input_path)?;
    fs::remove_file(&output_path)?;
    Ok(())
}

#[test]
fn given_missing_input_file_when_converted_then_returns_read_file_error() {
    let missing_path = build_temp_manifest_path("missing-input");
    let output_path = build_temp_manifest_path("missing-output");

    let result = convert_manifest_file(&missing_path, &output_path);

    assert!(matches!(
        result,
        Err(ConversionError::ReadFile { path, .. }) if path == missing_path
    ));
    assert!(!output_path.exists());
}
