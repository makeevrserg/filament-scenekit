use crate::pack::model::{ColorSpace, PackError};
use crate::pack::util::{MATERIALS_DIR, create_dir, list_params, read_json, write_bytes};
use serde_json::{Map, Value, json};
use sk_core::manifest::model::Manifest;
use std::collections::BTreeMap;
use std::path::Path;

fn select_fields(entry: &Value, fields: &[&str]) -> Value {
    Value::Object(
        fields
            .iter()
            .filter_map(|field| Some(((*field).to_string(), entry.get(*field)?.clone())))
            .collect(),
    )
}

fn record_sampler_images(
    used: &mut BTreeMap<usize, ColorSpace>,
    manifest: &Manifest,
    sampler: &Value,
) -> Result<(), PackError> {
    let is_srgb = sampler
        .get("srgb")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let color_space = if is_srgb {
        ColorSpace::Srgb
    } else {
        ColorSpace::Linear
    };
    let textures = sampler
        .get("textures")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64);
    for image in textures.filter_map(|texture| manifest.textures.get(texture as usize)?.source) {
        if used
            .insert(image, color_space)
            .is_some_and(|earlier| earlier != color_space)
        {
            return Err(PackError::ConflictingColorSpace { image });
        }
    }
    Ok(())
}

fn select_runtime_paths(params: &Value) -> Map<String, Value> {
    params
        .get("paths")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(_, entry)| entry.get("uniform").is_some_and(Value::is_string))
        .map(|(path, entry)| (path.clone(), json!({ "uniform": entry.get("uniform") })))
        .collect()
}

pub(crate) fn collect_used_images(
    folder: &Path,
    manifest: &Manifest,
) -> Result<BTreeMap<usize, ColorSpace>, PackError> {
    let mut used = BTreeMap::new();
    for path in list_params(&folder.join(MATERIALS_DIR))? {
        let params = read_json(&path)?;
        let samplers = params
            .get("samplers")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or_default();
        for sampler in samplers {
            record_sampler_images(&mut used, manifest, sampler)?;
        }
    }
    Ok(used)
}

pub(crate) fn pack_material_params(folder: &Path, staging: &Path) -> Result<usize, PackError> {
    let materials = folder.join(MATERIALS_DIR);
    let target = staging.join(MATERIALS_DIR);
    create_dir(&target)?;
    let param_paths = list_params(&materials)?;
    for path in &param_paths {
        let params = read_json(path)?;
        let paths = select_runtime_paths(&params);
        let keep = |key: &str, fields: &[&str]| -> Value {
            let entries = params
                .get(key)
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or_default();
            Value::Array(
                entries
                    .iter()
                    .map(|entry| select_fields(entry, fields))
                    .collect(),
            )
        };
        let runtime = json!({
            "blending": params.get("blending"),
            "variants": keep("variants", &["kind", "file", "key"]),
            "uniforms": keep("uniforms", &["name", "type", "default"]),
            "samplers": keep("samplers", &["name", "type", "srgb", "width", "height", "textures"]),
            "paths": paths,
            "clearWhen": params.get("clearWhen"),
        });
        let name = path
            .file_name()
            .ok_or_else(|| PackError::MissingFileName { path: path.clone() })?;
        write_bytes(&target.join(name), runtime.to_string().as_bytes())?;
    }
    Ok(param_paths.len())
}
