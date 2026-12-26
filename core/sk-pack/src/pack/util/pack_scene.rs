use crate::astc::model::Basisu;
use crate::pack::model::{BakeTools, PackError};
use crate::pack::util::{
    ASTC_DIR, CURLS_DIR, MANIFEST_FILE, MESHES_DIR, PACKED_DIR, STAGING_DIR, TEXTURES_DIR,
    TIMELINES_FILE, WORK_DIR, bake_curl_paths, bake_meshes, bake_textures,
    collect_optimization_warnings, collect_used_images, create_dir, format_texture_report,
    pack_material_params, remove_dir, write_bytes,
};
use crate::verify::util::verify_same_scene;
use serde_json::Value;
use sk_core::manifest::model::{Manifest, Timeline};
use sk_core::process::api::ToolRunner;
use sk_core::timeline::util::encode_timelines;
use std::path::Path;
use std::sync::atomic::AtomicBool;

fn parse_manifest(source: &str, path: &Path) -> Result<Manifest, PackError> {
    serde_json::from_str(source).map_err(|error| PackError::ParseJson {
        path: path.to_path_buf(),
        source: Box::new(error),
    })
}

fn parse_tree(source: &str, path: &Path) -> Result<Value, PackError> {
    serde_json::from_str(source).map_err(|error| PackError::ParseJson {
        path: path.to_path_buf(),
        source: Box::new(error),
    })
}

fn serialize_tree(tree: &Value) -> Result<String, PackError> {
    serde_json::to_string(tree).map_err(|error| PackError::SerializeJson {
        source: Box::new(error),
    })
}

fn write_baked_timelines(
    staging: &Path,
    timelines: &[Timeline],
    tree: &mut Value,
) -> Result<Option<Vec<u8>>, PackError> {
    let root = tree.as_object_mut().ok_or(PackError::MissingField {
        part: "root object".to_string(),
    })?;
    if timelines.is_empty() {
        root.remove("bakedTimelinesUri");
        return Ok(None);
    }
    let blob = encode_timelines(timelines)?;
    write_bytes(&staging.join(TIMELINES_FILE), &blob)?;
    root.remove("timelines");
    root.insert(
        "bakedTimelinesUri".to_string(),
        Value::String(format!("{PACKED_DIR}/{TIMELINES_FILE}")),
    );
    Ok(Some(blob))
}

fn write_baked_curls(
    staging: &Path,
    curls: &[Vec<u8>],
    tree: &mut Value,
) -> Result<String, PackError> {
    let root = tree.as_object_mut().ok_or(PackError::MissingField {
        part: "root object".to_string(),
    })?;
    root.remove("bakedCurlPaths");
    if curls.is_empty() {
        root.remove("bakedCurlPathUris");
        return serialize_tree(tree);
    }
    let curls_dir = staging.join(CURLS_DIR);
    create_dir(&curls_dir)?;
    let mut uris = Vec::with_capacity(curls.len());
    for (index, blob) in curls.iter().enumerate() {
        let name = format!("{index}.skcurl");
        write_bytes(&curls_dir.join(&name), blob)?;
        uris.push(Value::String(format!("{PACKED_DIR}/{CURLS_DIR}/{name}")));
    }
    root.insert("bakedCurlPathUris".to_string(), Value::Array(uris));
    serialize_tree(tree)
}

pub fn pack_scene(
    folder: &Path,
    basisu: &Basisu,
    runner: &dyn ToolRunner,
    cancel: &AtomicBool,
) -> Result<String, PackError> {
    let source_path = folder.join(MANIFEST_FILE);
    let source = std::fs::read_to_string(&source_path).map_err(|error| PackError::Io {
        path: source_path.clone(),
        source: Box::new(error),
    })?;
    let manifest = parse_manifest(&source, &source_path)?;
    let mut tree = parse_tree(&source, &source_path)?;
    let staging = folder.join(STAGING_DIR);
    remove_dir(&staging)?;
    create_dir(&staging.join(TEXTURES_DIR))?;
    create_dir(&staging.join(ASTC_DIR))?;
    create_dir(&staging.join(MESHES_DIR))?;
    let used = collect_used_images(folder, &manifest)?;
    let tools = BakeTools {
        basisu,
        runner,
        cancel,
    };
    let textures = bake_textures(folder, &staging, &manifest, &used, tools, &mut tree)?;
    remove_dir(&staging.join(WORK_DIR))?;
    let meshes = bake_meshes(folder, &staging, &manifest, &mut tree)?;
    let params = pack_material_params(folder, &staging)?;
    let prelim = serialize_tree(&tree)?;
    let curls = bake_curl_paths(&prelim)?;
    let timelines = write_baked_timelines(&staging, &manifest.timelines, &mut tree)?;
    let packed = write_baked_curls(&staging, &curls, &mut tree)?;
    verify_same_scene(&source, &packed, timelines.as_deref(), &curls, &staging)?;
    write_bytes(&staging.join(MANIFEST_FILE), packed.as_bytes())?;
    let target = folder.join(PACKED_DIR);
    remove_dir(&target)?;
    std::fs::rename(&staging, &target).map_err(|error| PackError::Io {
        path: target,
        source: Box::new(error),
    })?;
    let timeline_bytes = timelines.as_ref().map_or(0, Vec::len);
    let summary = format!(
        "packed {}: manifest {} -> {} bytes, timelines {} bytes, {} textures, {meshes} meshes, {params} material params, {} baked curl paths",
        folder.display(),
        source.len(),
        packed.len(),
        timeline_bytes,
        textures.len(),
        curls.len()
    );
    let warnings = collect_optimization_warnings(folder, &manifest, &textures)?;
    let lines: Vec<String> = std::iter::once(summary)
        .chain(format_texture_report(&textures))
        .chain(warnings)
        .collect();
    Ok(lines.join("\n"))
}
