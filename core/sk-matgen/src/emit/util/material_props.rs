use crate::graph::model::Uniform;
use serde_json::Value;

fn sanitize_ident(id: &str) -> String {
    id.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect()
}

pub(crate) fn resolve_shading_model(material: &Value) -> &'static str {
    if material.get("materialType").and_then(Value::as_str) != Some("lit") {
        return "unlit";
    }
    if material.get("transmission").is_none() && material.get("diffuseTransmission").is_some() {
        return "subsurface";
    }
    "lit"
}

pub(crate) fn resolve_blending(material: &Value) -> &'static str {
    match material.get("alphaMode").and_then(Value::as_str) {
        Some("blend") => "fade",
        Some("add") => "add",
        Some("masked" | "mask") => "masked",
        _ => "opaque",
    }
}

pub(crate) fn format_uniform_decl(uniform: &Uniform) -> String {
    let precision = if uniform.high {
        ", precision : high"
    } else {
        ""
    };
    format!(
        "        {{ type : {}, name : {}{precision} }}",
        uniform.ty.as_mat_type(),
        uniform.name,
    )
}

pub(crate) fn build_shader_name(file: &str) -> String {
    format!("sk_{}", sanitize_ident(file))
}
