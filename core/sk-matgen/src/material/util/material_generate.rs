use crate::emit::model::{SceneVariants, ShaderMode};
use crate::emit::util::{build_shader_name, emit_flow_source, emit_material_source};
use crate::graph::model::Compiled;
use crate::graph::util::compile_graph;
use crate::material::model::{
    Kind, Material, MaterialError, MotionMaterials, Options, Output, Shader, Variant,
};
use crate::material::util::build_params_json;
use crate::usage::model::Usage;
use crate::usage::util::{scan_usage, select_block_materials};
use serde_json::Value;
use sk_core::scene::model::Prepared;
use std::collections::HashMap;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn build_shader_key(source: &str) -> String {
    let hash = source.bytes().fold(FNV_OFFSET, |acc, byte| {
        let mixed = acc ^ u64::from(byte);
        mixed.wrapping_mul(FNV_PRIME)
    });
    format!("{hash:016x}")
}

fn collect_datablock_materials(manifest: &Value, datablocks: &[String]) -> Vec<String> {
    let blocks = manifest
        .get("datablocks")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut materials: Vec<String> = blocks
        .iter()
        .filter(|block| {
            block
                .get("uid")
                .and_then(Value::as_str)
                .is_some_and(|uid| datablocks.iter().any(|datablock| datablock == uid))
        })
        .flat_map(select_block_materials)
        .collect();
    materials.sort_unstable();
    materials.dedup();
    materials
}

fn select_motion_materials(
    manifest_json: &str,
    manifest: &Value,
) -> Result<MotionMaterials, MaterialError> {
    let prepared = Prepared::from_json(manifest_json)?;
    let all = collect_datablock_materials(manifest, &prepared.select_motion_datablocks());
    let with_curl = collect_datablock_materials(manifest, &prepared.select_motion_curl_datablocks());
    Ok(MotionMaterials { all, with_curl })
}

fn resolve_scene_variants(manifest: &Value) -> SceneVariants {
    let settings = manifest.get("renderSettings");
    let shadowing = settings
        .and_then(|value| value.get("shadowingEnabled"))
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let lights_cast = manifest
        .get("lights")
        .and_then(Value::as_array)
        .is_some_and(|lights| {
            lights.iter().any(|light| {
                let is_directional = !matches!(
                    light.get("lightType").and_then(Value::as_str),
                    None | Some("point" | "spot")
                );
                light
                    .get("castShadows")
                    .and_then(Value::as_bool)
                    .unwrap_or(is_directional)
            })
        });
    let has_shadows = shadowing && lights_cast;
    let shadow_type = settings
        .and_then(|value| value.get("shadowType"))
        .and_then(Value::as_str);
    let has_vsm = has_shadows
        && shadow_type.is_some_and(|value| value.eq_ignore_ascii_case("vsm"));
    let has_ssr = settings
        .and_then(|value| value.pointer("/screenSpaceReflections/enabled"))
        .and_then(Value::as_bool)
        == Some(true);
    let has_fog = settings
        .and_then(|value| value.pointer("/fog/enabled"))
        .and_then(Value::as_bool)
        == Some(true);
    let has_taa = settings
        .and_then(|value| value.pointer("/taa/enabled"))
        .and_then(Value::as_bool)
        == Some(true);
    SceneVariants {
        has_shadows,
        has_vsm,
        has_ssr,
        has_fog,
        has_taa,
    }
}

fn collect_material_kinds(id: &str, usage: &Usage, motion: &[String]) -> Vec<Kind> {
    let mut kinds = Vec::new();
    if usage.generated.contains(id) {
        kinds.push(Kind::Generated);
    }
    if usage.mesh.contains(id) {
        kinds.push(Kind::Mesh);
    }
    if usage.instanced.contains(id) {
        kinds.push(Kind::Instanced);
    }
    if usage.flow.contains(id) {
        kinds.push(Kind::Flow);
    }
    if motion.iter().any(|entry| entry == id) {
        kinds.push(Kind::Motion);
    }
    if kinds.is_empty() {
        kinds.push(Kind::Generated);
    }
    kinds
}

fn render_variant_source(
    name: &str,
    material: &Value,
    compiled: &Compiled,
    kind: Kind,
    has_curl: bool,
    variants: SceneVariants,
) -> String {
    let mode = match kind {
        Kind::Flow => return emit_flow_source(name, compiled, variants),
        Kind::Generated => ShaderMode::Generated,
        Kind::Mesh => ShaderMode::Mesh,
        Kind::Instanced => ShaderMode::Instanced,
        Kind::Motion if has_curl => ShaderMode::Motion,
        Kind::Motion => ShaderMode::MotionRandom,
    };
    emit_material_source(name, material, compiled, mode, variants)
}

fn register_shader_variant(
    id: &str,
    kind: Kind,
    content: String,
    source_builder: impl FnOnce(&str) -> String,
    shader_files: &mut HashMap<String, Variant>,
    shaders: &mut Vec<Shader>,
) -> Variant {
    if let Some(known) = shader_files.get(&content) {
        return Variant {
            kind,
            shader: known.shader.clone(),
            key: known.key.clone(),
        };
    }
    let file = format!("{id}{}", kind.as_suffix());
    let shader_name = build_shader_name(&file);
    let source = source_builder(&shader_name);
    let key = build_shader_key(&content);
    shaders.push(Shader {
        file: file.clone(),
        source,
    });
    shader_files.insert(
        content,
        Variant {
            kind,
            shader: file.clone(),
            key: key.clone(),
        },
    );
    Variant {
        kind,
        shader: file,
        key,
    }
}

fn parse_manifest_value(manifest_json: &str) -> Result<Value, MaterialError> {
    serde_json::from_str(manifest_json).map_err(|error| MaterialError::Json {
        source: Box::new(error),
    })
}

pub fn generate_full(manifest_json: &str, options: &Options) -> Result<Output, MaterialError> {
    let manifest = parse_manifest_value(manifest_json)?;
    let material_overrides = manifest
        .get("materialOverrides")
        .and_then(Value::as_array)
        .ok_or(MaterialError::MissingOverrides)?;
    let usage = scan_usage(&manifest);
    let scene_variants = resolve_scene_variants(&manifest);
    let motion = select_motion_materials(manifest_json, &manifest)?;
    let mut out = Output {
        shaders: Vec::new(),
        materials: Vec::new(),
        warnings: Vec::new(),
    };
    let mut shader_files = HashMap::new();
    for material in material_overrides {
        let id = material
            .get("id")
            .and_then(Value::as_str)
            .ok_or(MaterialError::MissingMaterialId)?
            .to_string();
        let compiled = compile_graph(
            material,
            &manifest,
            options.asset_root.as_deref(),
            &mut out.warnings,
        )
        .map_err(|source| MaterialError::Graph {
            id: id.clone(),
            source,
        })?;
        let kinds = collect_material_kinds(&id, &usage, &motion.all);
        let has_curl = motion.with_curl.iter().any(|entry| entry == &id);
        let render = |shader_name: &str, kind: Kind| {
            render_variant_source(shader_name, material, &compiled, kind, has_curl, scene_variants)
        };
        let variants: Vec<Variant> = kinds
            .into_iter()
            .map(|kind| {
                register_shader_variant(
                    &id,
                    kind,
                    render("", kind),
                    |shader_name| render(shader_name, kind),
                    &mut shader_files,
                    &mut out.shaders,
                )
            })
            .collect();
        let params = build_params_json(&id, material, &compiled, &variants);
        out.materials.push(Material {
            id,
            variants,
            params,
        });
    }
    Ok(out)
}

pub fn generate_shaders(manifest_json: &str) -> Vec<Shader> {
    let options = Options { asset_root: None };
    match generate_full(manifest_json, &options) {
        Ok(output) => output.shaders,
        Err(_) => Vec::new(),
    }
}
