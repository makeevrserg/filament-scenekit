use crate::emit::model::{SceneVariants, ShaderMode};
use crate::emit::util::{
    build_motion_pass_source, build_shader_name, emit_flow_source, emit_material_source,
};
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
use std::path::Path;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

pub(crate) fn build_shader_key(source: &str) -> String {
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

fn select_motion_materials(prepared: &Prepared, manifest: &Value) -> MotionMaterials {
    let all = collect_datablock_materials(manifest, &prepared.select_motion_datablocks());
    let with_curl =
        collect_datablock_materials(manifest, &prepared.select_motion_curl_datablocks());
    MotionMaterials { all, with_curl }
}

fn is_render_setting_enabled(manifest: &Value, section: &str) -> bool {
    let render_path = format!("/renderSettings/{section}/enabled");
    let view_path = format!("/view/{section}/enabled");
    manifest.pointer(&render_path).and_then(Value::as_bool) == Some(true)
        || manifest.pointer(&view_path).and_then(Value::as_bool) == Some(true)
}

fn is_render_settings_target(target: &str) -> bool {
    let root = target
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or_default();
    root.eq_ignore_ascii_case("render_settings")
        || root.eq_ignore_ascii_case("renderSettings")
        || root.eq_ignore_ascii_case("view")
}

fn matches_setting_key(segment: &str, keys: &[&str]) -> bool {
    keys.iter().any(|key| segment.eq_ignore_ascii_case(key))
}

fn is_pointer_targeting_setting(pointer: &str, keys: &[&str]) -> bool {
    let mut segments = pointer.trim_start_matches('/').split('/');
    let Some(root) = segments.next() else {
        return false;
    };
    if !is_render_settings_target(root) {
        return false;
    }
    segments
        .next()
        .is_some_and(|segment| matches_setting_key(segment, keys))
}

fn is_timeline_animating_setting(manifest: &Value, keys: &[&str]) -> bool {
    manifest
        .get("timelines")
        .and_then(Value::as_array)
        .is_some_and(|timelines| {
            timelines
                .iter()
                .filter_map(|timeline| timeline.get("keyedObjects").and_then(Value::as_array))
                .flatten()
                .filter(|object| {
                    object
                        .get("target")
                        .and_then(Value::as_str)
                        .is_some_and(is_render_settings_target)
                })
                .filter_map(|object| object.get("channels").and_then(Value::as_array))
                .flatten()
                .filter_map(|channel| channel.get("property").and_then(Value::as_str))
                .any(|property| {
                    let head = property
                        .trim_start_matches('/')
                        .split('/')
                        .next()
                        .unwrap_or_default();
                    matches_setting_key(head, keys)
                })
        })
}

fn is_render_setting_animated(manifest: &Value, prepared: &Prepared, keys: &[&str]) -> bool {
    prepared
        .select_property_pointers()
        .any(|pointer| is_pointer_targeting_setting(pointer, keys))
        || is_timeline_animating_setting(manifest, keys)
}

fn resolve_scene_variants(manifest: &Value, prepared: &Prepared) -> SceneVariants {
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
    let has_shadows = lights_cast;
    let has_vsm = has_shadows;
    let has_ssr = is_render_setting_enabled(manifest, "screenSpaceReflections");
    let has_fog = is_render_setting_enabled(manifest, "fog")
        || is_render_setting_animated(manifest, prepared, &["fog"]);
    let has_motion_vectors = is_render_setting_enabled(manifest, "taa")
        || is_render_setting_enabled(manifest, "temporalAntiAliasing")
        || is_render_setting_animated(
            manifest,
            prepared,
            &["taa", "temporalAntiAliasing", "temporal_anti_aliasing"],
        );
    SceneVariants {
        has_shadows,
        has_vsm,
        has_ssr,
        has_fog,
        has_motion_vectors,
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
        if !kinds.contains(&Kind::Instanced) {
            kinds.push(Kind::Instanced);
        }
        kinds.push(Kind::Motion);
        kinds.push(Kind::MotionPass);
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
        Kind::MotionPass => return build_motion_pass_source(name, has_curl),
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

fn compile_material_graph(
    id: &str,
    material: &Value,
    manifest: &Value,
    asset_root: Option<&Path>,
    warnings: &mut Vec<String>,
) -> Result<Compiled, MaterialError> {
    compile_graph(material, manifest, asset_root, warnings).map_err(|source| MaterialError::Graph {
        id: id.to_string(),
        source,
    })
}

pub fn generate_full(manifest_json: &str, options: &Options) -> Result<Output, MaterialError> {
    let manifest = parse_manifest_value(manifest_json)?;
    let material_overrides = manifest
        .get("materialOverrides")
        .and_then(Value::as_array)
        .ok_or(MaterialError::MissingOverrides)?;
    let usage = scan_usage(&manifest);
    let prepared = Prepared::from_json(manifest_json)?;
    let scene_variants = resolve_scene_variants(&manifest, &prepared);
    let motion = select_motion_materials(&prepared, &manifest);
    let asset_root = options.asset_root.as_deref();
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
        let compiled =
            compile_material_graph(&id, material, &manifest, asset_root, &mut out.warnings)?;
        let kinds = collect_material_kinds(&id, &usage, &motion.all);
        let has_curl = motion.with_curl.iter().any(|entry| entry == &id);
        let render = |name: &str, kind: Kind| {
            render_variant_source(name, material, &compiled, kind, has_curl, scene_variants)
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
