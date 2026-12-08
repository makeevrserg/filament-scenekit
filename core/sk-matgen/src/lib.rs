mod emit;
mod graph;
mod imgsize;
mod usage;

use graph::{Compiled, Ty, Uniform};
use serde_json::{json, Map, Value};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Generated,
    Mesh,
    Instanced,
    Flow,
}

impl Kind {
    pub fn suffix(self) -> &'static str {
        match self {
            Kind::Generated => "",
            Kind::Mesh => ".mesh",
            Kind::Instanced => ".instanced",
            Kind::Flow => ".flow",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Generated => "generated",
            Kind::Mesh => "mesh",
            Kind::Instanced => "instanced",
            Kind::Flow => "flow",
        }
    }
}

#[derive(Clone, Default)]
pub struct Options {
    pub asset_root: Option<PathBuf>,
}

pub struct Variant {
    pub id: String,
    pub kind: Kind,
    pub source: String,
}

pub struct Material {
    pub id: String,
    pub variants: Vec<Variant>,
    pub params: Value,
}

pub struct Output {
    pub materials: Vec<Material>,
    pub warnings: Vec<String>,
}

pub fn generate(manifest_json: &str) -> Vec<(String, String)> {
    match generate_full(manifest_json, &Options::default()) {
        Ok(out) => out
            .materials
            .into_iter()
            .flat_map(|m| m.variants.into_iter().map(|v| (v.id, v.source)))
            .collect(),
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
    let mut out = Output { materials: Vec::new(), warnings: Vec::new() };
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
        let variants = kinds
            .iter()
            .map(|k| Variant {
                id: format!("{}{}", id, k.suffix()),
                kind: *k,
                source: if *k == Kind::Flow { emit::flow_source(&id, &c) } else { emit::source(&id, m, &c, *k) },
            })
            .collect();
        out.materials.push(Material { params: params_json(&id, m, &c, &kinds), id, variants });
    }
    Ok(out)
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

fn params_json(id: &str, m: &Value, c: &Compiled, kinds: &[Kind]) -> Value {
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
    if kinds.contains(&Kind::Instanced) {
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
        "variants": kinds
            .iter()
            .map(|k| json!({ "id": format!("{}{}", id, k.suffix()), "kind": k.name(), "file": format!("{}{}.mat", id, k.suffix()) }))
            .collect::<Vec<_>>(),
        "uniforms": uniforms.iter().map(|u| uniform_json(u)).collect::<Vec<_>>(),
        "samplers": samplers,
        "paths": paths,
    })
}
