use crate::graph::model::{Ty, Uniform};
use crate::graph::util::read_value;
use serde_json::Value;

fn build_surface_uniform(
    name: &str,
    ty: Ty,
    path: &str,
    kind: &'static str,
    value: Option<&Value>,
    assumed: &[f64],
) -> Uniform {
    let read = read_value(value, ty, assumed);
    Uniform {
        name: name.to_string(),
        ty,
        high: false,
        path: path.to_string(),
        node: None,
        input: None,
        kind,
        default: read.values,
        assumed: read.assumed,
        extra: None,
    }
}

fn is_surface_linked(links: Option<&Value>, key: &str) -> bool {
    links
        .and_then(|map| map.get(key))
        .is_some_and(Value::is_string)
}

fn append_rim_uniforms(material: &Value, out: &mut Vec<Uniform>) {
    let Some(rim) = material.get("rim") else {
        return;
    };
    out.push(build_surface_uniform(
        "rimColor",
        Ty::F3,
        "rim/color",
        "color",
        rim.get("color"),
        &[0.0, 0.0, 0.0],
    ));
    out.push(build_surface_uniform(
        "rimPower",
        Ty::F,
        "rim/power",
        "number",
        rim.get("power"),
        &[1.0],
    ));
}

fn append_transmission_uniforms(material: &Value, out: &mut Vec<Uniform>) {
    if material.get("diffuseTransmission").is_some() {
        out.push(build_surface_uniform(
            "diffuseTransmission",
            Ty::F,
            "diffuseTransmission",
            "number",
            material.get("diffuseTransmission"),
            &[0.0],
        ));
        out.push(build_surface_uniform(
            "diffuseTransmissionColor",
            Ty::F3,
            "diffuseTransmissionColor",
            "color",
            material.get("diffuseTransmissionColor"),
            &[1.0, 1.0, 1.0],
        ));
    }
    if material.get("transmission").is_some() {
        out.push(build_surface_uniform(
            "transmissionFactor",
            Ty::F,
            "transmission",
            "number",
            material.get("transmission"),
            &[0.0],
        ));
        out.push(build_surface_uniform(
            "ior",
            Ty::F,
            "ior",
            "number",
            material.get("ior"),
            &[1.5],
        ));
    }
}

fn append_lit_uniforms(material: &Value, links: Option<&Value>, out: &mut Vec<Uniform>) {
    append_rim_uniforms(material, out);
    append_transmission_uniforms(material, out);
    if is_surface_linked(links, "bump") {
        out.push(build_surface_uniform(
            "bumpHeight",
            Ty::F,
            "bumpHeight",
            "number",
            material.get("bumpHeight"),
            &[1.0],
        ));
    }
}

pub(crate) fn build_surface_uniforms(material: &Value) -> Vec<Uniform> {
    let is_lit = material.get("materialType").and_then(Value::as_str) == Some("lit");
    let links = material.get("links");
    let mut out = vec![build_surface_uniform(
        "baseColorFactor",
        Ty::F4,
        "baseColor",
        "color4",
        material.get("baseColor"),
        &[1.0, 1.0, 1.0, 1.0],
    )];
    if is_lit {
        out.push(build_surface_uniform(
            "metallicFactor",
            Ty::F,
            "metallic",
            "number",
            material.get("metallic"),
            &[0.0],
        ));
        out.push(build_surface_uniform(
            "roughnessFactor",
            Ty::F,
            "roughness",
            "number",
            material.get("roughness"),
            &[0.5],
        ));
    }
    if !is_surface_linked(links, "emissive") {
        out.push(build_surface_uniform(
            "emissiveFactor",
            Ty::F3,
            "emissive",
            "color",
            material.get("emissive"),
            &[0.0, 0.0, 0.0],
        ));
    }
    out.push(build_surface_uniform(
        "emissiveStrength",
        Ty::F,
        "emissiveStrength",
        "number",
        material.get("emissiveStrength"),
        &[1.0],
    ));
    if is_lit {
        append_lit_uniforms(material, links, &mut out);
    }
    out
}
