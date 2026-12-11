mod astc;
mod ktx2;
mod mesh;
mod pixels;
mod verify;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{Value, json};
use sk_core::manifest::Manifest;

use crate::astc::Basisu;

const PACKED_DIR: &str = "packed";
const STAGING_DIR: &str = "packed.tmp";
const MANIFEST_FILE: &str = "manifest.json";
const TEXTURES_DIR: &str = "textures";
const ASTC_DIR: &str = "astc";
const WORK_DIR: &str = "astc-work";
const BASISU_RELATIVE_TO_HOME: &str = "Desktop/scenekit/tools/filament/bin/basisu";
const COLOR_PSNR_TARGET: f64 = 40.0;
const MESHES_DIR: &str = "meshes";
const MATERIALS_DIR: &str = "materials";
const PARAMS_SUFFIX: &str = ".params.json";

#[derive(Clone, Copy, PartialEq, Eq)]
enum ColorSpace {
    Srgb,
    Linear,
}

struct TextureReport {
    index: usize,
    width: u32,
    height: u32,
    color_space: ColorSpace,
    rgba8_bytes: usize,
    astc_bytes: usize,
    rgb_psnr: f64,
    alpha_psnr: Option<f64>,
}

fn main() -> ExitCode {
    let mut basisu = PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(BASISU_RELATIVE_TO_HOME);
    let mut folders = Vec::new();
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--basisu" => match arguments.next() {
                Some(path) => basisu = PathBuf::from(path),
                None => return usage(),
            },
            _ => folders.push(argument),
        }
    }
    let [folder] = folders.as_slice() else { return usage() };
    match pack(Path::new(folder), &Basisu::new(basisu)) {
        Ok(summary) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("sk-pack {folder}: {error}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("usage: sk-pack <scene folder> [--basisu <path>]");
    ExitCode::FAILURE
}

fn pack(folder: &Path, basisu: &Basisu) -> Result<String, String> {
    let source_path = folder.join(MANIFEST_FILE);
    let source = std::fs::read_to_string(&source_path).map_err(|error| format!("{}: {error}", source_path.display()))?;
    let manifest: Manifest = serde_json::from_str(&source).map_err(|error| format!("{}: {error}", source_path.display()))?;
    let mut tree: Value = serde_json::from_str(&source).map_err(|error| format!("{}: {error}", source_path.display()))?;
    let staging = folder.join(STAGING_DIR);
    remove_dir(&staging)?;
    create_dir(&staging.join(TEXTURES_DIR))?;
    create_dir(&staging.join(ASTC_DIR))?;
    create_dir(&staging.join(MESHES_DIR))?;
    let used = find_used_images(folder, &manifest)?;
    let textures = bake_textures(folder, &staging, &manifest, &used, basisu, &mut tree)?;
    remove_dir(&staging.join(WORK_DIR))?;
    let meshes = bake_meshes(folder, &staging, &manifest, &mut tree)?;
    let params = pack_params(folder, &staging)?;
    let packed = serde_json::to_string(&tree).map_err(|error| error.to_string())?;
    verify::check_same_scene(&source, &packed)?;
    write(&staging.join(MANIFEST_FILE), packed.as_bytes())?;
    let target = folder.join(PACKED_DIR);
    remove_dir(&target)?;
    std::fs::rename(&staging, &target).map_err(|error| format!("{}: {error}", target.display()))?;
    let summary = format!("packed {}: manifest {} -> {} bytes, {} textures, {meshes} meshes, {params} material params", folder.display(), source.len(), packed.len(), textures.len());
    Ok(std::iter::once(summary).chain(texture_report(&textures)).collect::<Vec<_>>().join("\n"))
}

fn texture_report(textures: &[TextureReport]) -> Vec<String> {
    let mut lines: Vec<String> = textures
        .iter()
        .map(|texture| {
            let space = if texture.color_space == ColorSpace::Srgb { "srgb" } else { "linear" };
            let alpha = texture.alpha_psnr.map_or(String::new(), |psnr| format!(", alpha {psnr:.1} dB"));
            let flag = if texture.color_space == ColorSpace::Srgb && texture.rgb_psnr < COLOR_PSNR_TARGET { " BELOW TARGET" } else { "" };
            format!(
                "  texture {} {}x{} {space}: rgba8 {} -> astc4x4 {} bytes, psnr {:.1} dB{alpha}{flag}",
                texture.index, texture.width, texture.height, texture.rgba8_bytes, texture.astc_bytes, texture.rgb_psnr
            )
        })
        .collect();
    let worst = textures.iter().min_by(|left, right| left.rgb_psnr.total_cmp(&right.rgb_psnr));
    if let Some(texture) = worst {
        lines.push(format!("  worst psnr {:.1} dB (texture {}, target {COLOR_PSNR_TARGET} dB for colour)", texture.rgb_psnr, texture.index));
    }
    lines
}

fn find_used_images(folder: &Path, manifest: &Manifest) -> Result<BTreeMap<usize, ColorSpace>, String> {
    let mut used = BTreeMap::new();
    for path in list_params(&folder.join(MATERIALS_DIR))? {
        let params = read_json(&path)?;
        let samplers = params.get("samplers").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        for sampler in samplers {
            let color_space = if sampler.get("srgb").and_then(Value::as_bool).unwrap_or(false) { ColorSpace::Srgb } else { ColorSpace::Linear };
            let textures = sampler.get("textures").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_u64);
            for image in textures.filter_map(|texture| manifest.textures.get(texture as usize)?.source) {
                if used.insert(image, color_space).is_some_and(|earlier| earlier != color_space) {
                    return Err(format!("image {image} is sampled both as sRGB and as linear data; one baked file cannot serve both"));
                }
            }
        }
    }
    Ok(used)
}

fn pack_params(folder: &Path, staging: &Path) -> Result<usize, String> {
    let materials = folder.join(MATERIALS_DIR);
    let target = staging.join(MATERIALS_DIR);
    create_dir(&target)?;
    let mut packed = 0;
    for path in list_params(&materials)? {
        let params = read_json(&path)?;
        let paths: serde_json::Map<String, Value> = params
            .get("paths")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter(|(_, entry)| entry.get("uniform").is_some_and(Value::is_string))
            .map(|(path, entry)| (path.clone(), json!({ "uniform": entry.get("uniform") })))
            .collect();
        let keep = |key: &str, fields: &[&str]| -> Value {
            let entries = params.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
            Value::Array(entries.iter().map(|entry| select_fields(entry, fields)).collect())
        };
        let runtime = json!({
            "blending": params.get("blending"),
            "variants": keep("variants", &["kind", "file", "key"]),
            "uniforms": keep("uniforms", &["name", "type", "default"]),
            "samplers": keep("samplers", &["name", "type", "srgb", "width", "height", "textures"]),
            "paths": paths,
        });
        let name = path.file_name().ok_or_else(|| format!("{} has no file name", path.display()))?;
        write(&target.join(name), runtime.to_string().as_bytes())?;
        packed += 1;
    }
    Ok(packed)
}

fn select_fields(entry: &Value, fields: &[&str]) -> Value {
    Value::Object(fields.iter().filter_map(|field| Some((field.to_string(), entry.get(*field)?.clone()))).collect())
}

fn list_params(materials: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = match std::fs::read_dir(materials) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", materials.display())),
    };
    let mut paths = Vec::new();
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.to_string_lossy().ends_with(PARAMS_SUFFIX) {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))
}

fn bake_textures(
    folder: &Path,
    staging: &Path,
    manifest: &Manifest,
    used: &BTreeMap<usize, ColorSpace>,
    basisu: &Basisu,
    tree: &mut Value,
) -> Result<Vec<TextureReport>, String> {
    let mut reports = Vec::new();
    for (index, image) in manifest.images.iter().enumerate() {
        let Some(&color_space) = used.get(&index) else { continue };
        let Some(uri) = image.uri.as_deref().filter(|uri| !uri.is_empty()) else { continue };
        let path = folder.join(uri);
        let bytes = std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let pixels = pixels::decode(&bytes).map_err(|error| format!("{}: {error}", path.display()))?;
        let rgba8 = ktx2::encode_rgba8(&pixels);
        let astc = basisu
            .encode(&pixels, color_space == ColorSpace::Srgb, &staging.join(WORK_DIR).join(index.to_string()))
            .map_err(|error| format!("{}: {error}", path.display()))?;
        write(&staging.join(TEXTURES_DIR).join(format!("{index}.ktx2")), &rgba8)?;
        write(&staging.join(ASTC_DIR).join(format!("{index}.ktx2")), &astc.bytes)?;
        set_field(tree, &["images"], index, "baked", json!(format!("{PACKED_DIR}/{TEXTURES_DIR}/{index}.ktx2")))?;
        set_field(tree, &["images"], index, "bakedAstc", json!(format!("{PACKED_DIR}/{ASTC_DIR}/{index}.ktx2")))?;
        reports.push(TextureReport {
            index,
            width: pixels.width,
            height: pixels.height,
            color_space,
            rgba8_bytes: rgba8.len(),
            astc_bytes: astc.bytes.len(),
            rgb_psnr: astc.rgb_psnr,
            alpha_psnr: astc.alpha_psnr,
        });
    }
    Ok(reports)
}

fn bake_meshes(folder: &Path, staging: &Path, manifest: &Manifest, tree: &mut Value) -> Result<usize, String> {
    let mut reader = mesh::SliceReader::new(folder);
    let mut baked = 0;
    for (block_index, block) in manifest.datablocks.iter().enumerate() {
        if block.procedural.is_some() {
            continue;
        }
        for (primitive_index, primitive) in block.primitives.iter().enumerate() {
            let Some(blob) = mesh::bake(primitive, &mut reader)? else { continue };
            let name = format!("{}_{primitive_index}.skmesh", block.uid);
            write(&staging.join(MESHES_DIR).join(&name), &blob)?;
            let reference = json!({ "uri": format!("{PACKED_DIR}/{MESHES_DIR}/{name}"), "byteOffset": 0, "byteLength": blob.len() });
            let primitives = tree
                .get_mut("datablocks")
                .and_then(|blocks| blocks.get_mut(block_index))
                .ok_or_else(|| format!("datablock {block_index} missing in the manifest tree"))?;
            set_field(primitives, &["primitives"], primitive_index, "baked", reference)?;
            baked += 1;
        }
    }
    Ok(baked)
}

fn set_field(tree: &mut Value, path: &[&str], index: usize, key: &str, value: Value) -> Result<(), String> {
    let mut node = tree;
    for part in path {
        node = node.get_mut(*part).ok_or_else(|| format!("manifest has no {part}"))?;
    }
    let entry = node.get_mut(index).and_then(Value::as_object_mut).ok_or_else(|| format!("{} entry {index} is not an object", path.join("/")))?;
    entry.insert(key.to_string(), value);
    Ok(())
}

fn write(path: &PathBuf, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|error| format!("{}: {error}", path.display()))
}

fn create_dir(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn remove_dir(path: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}
