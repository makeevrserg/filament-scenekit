use crate::emit::util::{resolve_blending, resolve_shading_model};
use crate::graph::model::{Compiled, Ty, Uniform};
use crate::material::model::{Kind, Variant};
use serde_json::{Map, Value, json};

const SURFACE_KEYS: [&str; 12] = [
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

fn build_uniform_json(uniform: &Uniform) -> Value {
    let default = if uniform.ty == Ty::F {
        json!(uniform.default[0])
    } else {
        json!(uniform.default)
    };
    json!({
        "name": uniform.name,
        "type": uniform.ty.as_mat_type(),
        "precision": if uniform.high { "high" } else { "default" },
        "path": uniform.path,
        "node": uniform.node,
        "input": uniform.input,
        "kind": uniform.kind,
        "default": default,
        "defaultSource": if uniform.assumed { "assumed" } else { "manifest" },
        "extra": uniform.extra,
    })
}

fn insert_surface_fallback_paths(paths: &mut Map<String, Value>) {
    for key in SURFACE_KEYS {
        if !paths.contains_key(key) {
            paths.insert(
                key.to_string(),
                json!({ "uniform": null, "reason": "not a uniform for this material" }),
            );
        }
    }
}

fn insert_node_fallback_paths(
    material: &Value,
    compiled: &Compiled,
    paths: &mut Map<String, Value>,
) {
    let Some(nodes) = material.get("nodes").and_then(Value::as_object) else {
        return;
    };
    for (node_id, node) in nodes {
        let is_compiled = compiled.order.iter().any(|entry| entry == node_id);
        let Some(inputs) = node.get("inputs").and_then(Value::as_object) else {
            continue;
        };
        for key in inputs.keys() {
            let path = format!("nodes/{node_id}/inputs/{key}");
            if paths.contains_key(&path) {
                continue;
            }
            let linked = node.pointer(&format!("/links/{key}")).is_some();
            let reason = if !is_compiled {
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

fn build_samplers_json(compiled: &Compiled, variants: &[Variant]) -> Vec<Value> {
    let mut samplers: Vec<Value> = compiled
        .groups
        .iter()
        .map(|group| {
            json!({
                "name": group.sampler,
                "type": "sampler2dArray",
                "srgb": group.srgb,
                "width": group.width,
                "height": group.height,
                "textures": group.textures,
            })
        })
        .collect();
    let has_instanced = variants
        .iter()
        .any(|variant| matches!(variant.kind, Kind::Instanced | Kind::Motion));
    if has_instanced {
        samplers.push(json!({
            "name": "instanceTransforms",
            "type": "sampler2d",
            "format": "RGBA32F",
            "layout": "4 texels per instance (columns of a column-major mat4), row = instance index",
            "variants": ["instanced"],
        }));
    }
    samplers
}

fn build_clear_when(material: &Value, compiled: &Compiled) -> Value {
    if resolve_blending(material) != "fade" {
        return Value::Null;
    }
    let Some(node_id) = material.pointer("/links/opacity").and_then(Value::as_str) else {
        return Value::Null;
    };
    let node = material.pointer(&format!("/nodes/{node_id}"));
    if node
        .and_then(|node| node.get("type"))
        .and_then(Value::as_str)
        != Some("mix")
    {
        return Value::Null;
    }
    if node.and_then(|node| node.pointer("/links/bg")).is_some() {
        return Value::Null;
    }
    let uniform = |input: &str| {
        compiled
            .nodes
            .iter()
            .find(|uniform| {
                uniform.node.as_deref() == Some(node_id) && uniform.input.as_deref() == Some(input)
            })
            .map(|uniform| uniform.name.clone())
    };
    match (uniform("mix"), uniform("bg")) {
        (Some(mix), Some(color)) => json!({ "mix": mix, "color": color }),
        _ => Value::Null,
    }
}

pub(crate) fn build_params_json(
    id: &str,
    material: &Value,
    compiled: &Compiled,
    variants: &[Variant],
) -> Value {
    let uniforms: Vec<&Uniform> = compiled
        .surface
        .iter()
        .chain(compiled.nodes.iter())
        .collect();
    let mut paths: Map<String, Value> = uniforms
        .iter()
        .map(|uniform| (uniform.path.clone(), json!({ "uniform": uniform.name })))
        .collect();
    insert_surface_fallback_paths(&mut paths);
    insert_node_fallback_paths(material, compiled, &mut paths);
    let samplers = build_samplers_json(compiled, variants);
    let variant_values: Vec<Value> = variants
        .iter()
        .map(|variant| {
            json!({
                "id": format!("{id}{}", variant.kind.as_suffix()),
                "kind": variant.kind.as_name(),
                "file": format!("{}.mat", variant.shader),
                "key": variant.key,
            })
        })
        .collect();
    let uniform_values: Vec<Value> = uniforms.into_iter().map(build_uniform_json).collect();
    json!({
        "material": id,
        "name": material.get("name"),
        "materialType": material.get("materialType"),
        "shadingModel": resolve_shading_model(material),
        "blending": resolve_blending(material),
        "doubleSided": material.get("doubleSided").and_then(Value::as_bool).unwrap_or(false),
        "variants": variant_values,
        "uniforms": uniform_values,
        "samplers": samplers,
        "paths": paths,
        "clearWhen": build_clear_when(material, compiled),
    })
}
