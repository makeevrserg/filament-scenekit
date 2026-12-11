mod emit;
mod graph;
mod imgsize;
mod usage;

use graph::{Compiled, Ty, Uniform};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::PathBuf;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Generated,
    Mesh,
    Instanced,
    Flow,
    Motion,
}

impl Kind {
    pub fn suffix(self) -> &'static str {
        match self {
            Kind::Generated => "",
            Kind::Mesh => ".mesh",
            Kind::Instanced => ".instanced",
            Kind::Flow => ".flow",
            Kind::Motion => ".motion",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Generated => "generated",
            Kind::Mesh => "mesh",
            Kind::Instanced => "instanced",
            Kind::Flow => "flow",
            Kind::Motion => "motion",
        }
    }
}

#[derive(Clone, Default)]
pub struct Options {
    pub asset_root: Option<PathBuf>,
}

pub struct Shader {
    pub file: String,
    pub source: String,
}

pub struct Variant {
    pub kind: Kind,
    pub shader: String,
    pub key: String,
}

pub struct Material {
    pub id: String,
    pub variants: Vec<Variant>,
    pub params: Value,
}

pub struct Output {
    pub shaders: Vec<Shader>,
    pub materials: Vec<Material>,
    pub warnings: Vec<String>,
}

pub fn generate(manifest_json: &str) -> Vec<(String, String)> {
    match generate_full(manifest_json, &Options::default()) {
        Ok(out) => out.shaders.into_iter().map(|shader| (shader.file, shader.source)).collect(),
        Err(_) => Vec::new(),
    }
}

pub fn generate_full(manifest_json: &str, opts: &Options) -> Result<Output, String> {
    let manifest: Value = serde_json::from_str(manifest_json).map_err(|e| e.to_string())?;
    let mats = manifest
        .get("materialOverrides")
        .and_then(Value::as_array)
        .ok_or_else(|| "manifest has no materialOverrides".to_string())?;
    let usage = usage::scan(&manifest);
    let motion = select_motion_materials(manifest_json, &manifest)?;
    let mut out = Output { shaders: Vec::new(), materials: Vec::new(), warnings: Vec::new() };
    let mut shader_files: HashMap<String, Variant> = HashMap::new();
    for m in mats {
        let id = m
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| "material without id".to_string())?
            .to_string();
        let c = graph::compile(m, &manifest, opts.asset_root.as_deref(), &mut out.warnings)
            .map_err(|e| format!("{}: {}", id, e))?;
        let mut kinds = vec![Kind::Generated];
        if usage.mesh.contains(&id) {
            kinds.push(Kind::Mesh);
        }
        if usage.instanced.contains(&id) {
            kinds.push(Kind::Instanced);
        }
        if usage.flow.contains(&id) {
            kinds.push(Kind::Flow);
        }
        if motion.contains(&id) {
            kinds.push(Kind::Motion);
        }
        let mut variants = Vec::new();
        for kind in kinds {
            let render = |name: &str| if kind == Kind::Flow { emit::flow_source(name, &c) } else { emit::source(name, m, &c, kind) };
            let content = render("");
            let variant = match shader_files.get(&content) {
                Some(known) => Variant { kind, shader: known.shader.clone(), key: known.key.clone() },
                None => {
                    let file = format!("{}{}", id, kind.suffix());
                    let source = render(&emit::build_shader_name(&file));
                    let key = build_shader_key(&source);
                    out.shaders.push(Shader { source, file: file.clone() });
                    shader_files.insert(content, Variant { kind, shader: file.clone(), key: key.clone() });
                    Variant { kind, shader: file, key }
                }
            };
            variants.push(variant);
        }
        out.materials.push(Material { params: params_json(&id, m, &c, &variants), id, variants });
    }
    Ok(out)
}

fn select_motion_materials(manifest_json: &str, manifest: &Value) -> Result<Vec<String>, String> {
    let prepared = sk_core::Prepared::from_json(manifest_json).map_err(|e| e.to_string())?;
    let datablocks = prepared.select_motion_datablocks();
    let blocks = manifest.get("datablocks").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let mut materials: Vec<String> = blocks
        .iter()
        .filter(|block| block.get("uid").and_then(Value::as_str).is_some_and(|uid| datablocks.iter().any(|datablock| datablock == uid)))
        .flat_map(usage::select_block_materials)
        .collect();
    materials.sort_unstable();
    materials.dedup();
    Ok(materials)
}

fn build_shader_key(source: &str) -> String {
    let hash = source.bytes().fold(FNV_OFFSET, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME));
    format!("{hash:016x}")
}

fn ty_name(t: Ty) -> &'static str {
    t.mat()
}

fn uniform_json(u: &Uniform) -> Value {
    let default = if u.ty == Ty::F { json!(u.default[0]) } else { json!(u.default) };
    json!({
        "name": u.name,
        "type": ty_name(u.ty),
        "precision": if u.high { "high" } else { "default" },
        "path": u.path,
        "node": u.node,
        "input": u.input,
        "kind": u.kind,
        "default": default,
        "defaultSource": if u.assumed { "assumed" } else { "manifest" },
        "extra": u.extra,
    })
}

fn params_json(id: &str, m: &Value, c: &Compiled, variants: &[Variant]) -> Value {
    let uniforms: Vec<&Uniform> = c.surface.iter().chain(c.nodes.iter()).collect();
    let mut paths = Map::new();
    for u in &uniforms {
        paths.insert(u.path.clone(), json!({ "uniform": u.name }));
    }
    let surface_keys = [
        "baseColor",
        "metallic",
        "roughness",
        "emissive",
        "emissiveStrength",
        "transmission",
        "ior",
        "bumpHeight",
        "rim/color",
        "rim/power",
        "diffuseTransmission",
        "diffuseTransmissionColor",
    ];
    for k in surface_keys {
        if !paths.contains_key(k) {
            paths.insert(k.to_string(), json!({ "uniform": null, "reason": "not a uniform for this material" }));
        }
    }
    if let Some(nodes) = m.get("nodes").and_then(Value::as_object) {
        for (nid, n) in nodes {
            let compiled = c.order.iter().any(|o| o == nid);
            let inputs = n.get("inputs").and_then(Value::as_object);
            for key in inputs.map(|i| i.keys().cloned().collect::<Vec<_>>()).unwrap_or_default() {
                let path = format!("nodes/{}/inputs/{}", nid, key);
                if paths.contains_key(&path) {
                    continue;
                }
                let linked = n.pointer(&format!("/links/{}", key)).is_some();
                let reason = if !compiled {
                    "node pruned (not reachable from a slot)"
                } else if linked {
                    "input is linked"
                } else {
                    "compile-time input"
                };
                paths.insert(path, json!({ "uniform": null, "reason": reason }));
            }
        }
    }
    let mut samplers: Vec<Value> = c
        .groups
        .iter()
        .map(|g| {
            json!({
                "name": g.sampler,
                "type": "sampler2dArray",
                "srgb": g.srgb,
                "width": g.width,
                "height": g.height,
                "textures": g.textures,
            })
        })
        .collect();
    if variants.iter().any(|variant| matches!(variant.kind, Kind::Instanced | Kind::Motion)) {
        samplers.push(json!({
            "name": "instanceTransforms",
            "type": "sampler2d",
            "format": "RGBA32F",
            "layout": "4 texels per instance (columns of a column-major mat4), row = instance index",
            "variants": ["instanced"],
        }));
    }
    json!({
        "material": id,
        "name": m.get("name"),
        "materialType": m.get("materialType"),
        "shadingModel": emit::shading_model(m),
        "blending": emit::blending(m),
        "doubleSided": m.get("doubleSided").and_then(Value::as_bool).unwrap_or(false),
        "variants": variants
            .iter()
            .map(|variant| json!({ "id": format!("{}{}", id, variant.kind.suffix()), "kind": variant.kind.name(), "file": format!("{}.mat", variant.shader), "key": variant.key }))
            .collect::<Vec<_>>(),
        "uniforms": uniforms.iter().map(|u| uniform_json(u)).collect::<Vec<_>>(),
        "samplers": samplers,
        "paths": paths,
    })
}
