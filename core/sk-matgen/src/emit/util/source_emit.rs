use crate::emit::model::{SceneVariants, ShaderMode};
use crate::emit::util::{
    build_motion_library, format_uniform_decl, format_variant_filter, resolve_blending,
    resolve_shading_model,
};
use crate::graph::model::Compiled;
use serde_json::Value;
use sk_core::motion::util::UNIFORM_SLOTS;

const BASE: &str = include_str!("../../glsl/base.glsl");
const NOISE_LATTICE: &str = include_str!("../../glsl/noise_lattice.glsl");
const NOISE_POST: &str = include_str!("../../glsl/noise_post.glsl");
const NOISE_FBM: &str = include_str!("../../glsl/noise.glsl");
const NOISE_OCTAVE: &str = include_str!("../../glsl/noise_octave.glsl");
const NOISE_TURBULENCE: &str = include_str!("../../glsl/noise_turbulence.glsl");
const BUMP: &str = include_str!("../../glsl/bump.glsl");

fn build_mediump_lattice() -> String {
    let renamed = [NOISE_LATTICE, NOISE_OCTAVE]
        .concat()
        .replace("sk_", "skm_");
    format!("    precision mediump float;\n{renamed}    precision highp float;\n")
}

fn build_header_params(compiled: &Compiled, instanced: bool, moving: bool) -> String {
    let mut params: Vec<String> = compiled
        .surface
        .iter()
        .chain(compiled.nodes.iter())
        .map(format_uniform_decl)
        .collect();
    for group in &compiled.groups {
        params.push(format!(
            "        {{ type : sampler2dArray, format : float, precision : high, name : {} }}",
            group.sampler
        ));
    }
    if instanced {
        params.push(
            "        { type : sampler2d, format : float, precision : high, name : instanceTransforms }"
                .to_string(),
        );
    }
    if moving {
        params.push(format!(
            "        {{ type : float4[{UNIFORM_SLOTS}], name : motion, precision : high }}"
        ));
    }
    format!("    parameters : [\n{}\n    ]", params.join(",\n"))
}

fn append_header_metadata(head: &mut Vec<String>, compiled: &Compiled, mode: ShaderMode) {
    let mut requires = Vec::new();
    if mode != ShaderMode::Mesh {
        requires.push("color");
    }
    if compiled.uv0 {
        requires.push("uv0");
    }
    if !requires.is_empty() {
        head.push(format!("    requires : [ {} ],", requires.join(", ")));
    }
    if compiled.noise {
        let mut vars = vec!["{ name : skPos, precision : high }"];
        if !compiled.vtx.is_empty() {
            vars.push("{ name : skVtx, precision : high }");
        }
        head.push(format!("    variables : [ {} ],", vars.join(", ")));
    }
}

fn build_material_header(
    name: &str,
    material: &Value,
    compiled: &Compiled,
    mode: ShaderMode,
    variants: SceneVariants,
) -> String {
    let model = resolve_shading_model(material);
    let blend = resolve_blending(material);
    let lit = model != "unlit";
    let moving = matches!(mode, ShaderMode::Motion | ShaderMode::MotionRandom);
    let instanced = mode == ShaderMode::Instanced || moving;
    let mut head = vec![
        format!("    name : {name},"),
        format!("    shadingModel : {model},"),
        format!("    blending : {blend},"),
    ];
    if blend == "masked" {
        head.push("    maskThreshold : 0.5,".to_string());
    }
    if blend == "fade" {
        head.push("    transparentShadow : true,".to_string());
    }
    if blend == "add" {
        head.push("    postLightingBlending : multiply,".to_string());
    }
    head.push("    culling : back,".to_string());
    let filter = format_variant_filter(variants, lit);
    head.push(format!("    variantFilter : {filter},"));
    if material.get("doubleSided").and_then(Value::as_bool) == Some(true) {
        head.push("    doubleSided : true,".to_string());
    }
    if model == "unlit" {
        head.push("    shadowMultiplier : false,".to_string());
    }
    head.push("    flipUV : false,".to_string());
    if instanced {
        head.push("    instanced : true,".to_string());
    }
    if lit && material.get("transmission").is_some() {
        head.push("    refractionMode : screenspace,".to_string());
        head.push("    refractionType : thin,".to_string());
    }
    append_header_metadata(&mut head, compiled, mode);
    head.push(build_header_params(compiled, instanced, moving));
    format!("material {{\n{}\n}}\n", head.join("\n"))
}

fn build_vertex_section(compiled: &Compiled, mode: ShaderMode, lit: bool) -> String {
    let moving = matches!(mode, ShaderMode::Motion | ShaderMode::MotionRandom);
    let instanced = mode == ShaderMode::Instanced || moving;
    let vertex_noise = !compiled.vtx.is_empty();
    let mut out = String::from("vertex {\n");
    if vertex_noise {
        out.push_str(BASE);
        let needs_fbm = compiled.vtx.iter().any(|line| line.contains("sk_fbm_acc("));
        if needs_fbm {
            out.push_str(NOISE_LATTICE);
            out.push_str(NOISE_POST);
            out.push_str(NOISE_FBM);
        }
        if compiled.vertex_octaves {
            out.push_str(&build_mediump_lattice());
        }
    }
    if moving {
        out.push_str(&build_motion_library(mode == ShaderMode::Motion));
    }
    out.push_str("    void materialVertex(inout MaterialVertexInputs material) {\n");
    if compiled.noise {
        out.push_str("        material.skPos = vec4(getPosition().xyz, 0.0);\n");
    }
    if vertex_noise {
        out.push_str("        material.skVtx = vec4(0.0);\n");
        for line in &compiled.vtx {
            out.push_str(line);
            out.push('\n');
        }
    }
    if moving {
        out.push_str("        mat4 sk_m = sk_motion_matrix(instance_index);\n        vec3 sk_p = (sk_m * vec4(getPosition().xyz, 1.0)).xyz;\n");
    } else if instanced {
        out.push_str(
            "        mat4 sk_m = mat4(\n            texelFetch(materialParams_instanceTransforms, ivec2(0, instance_index), 0),\n            texelFetch(materialParams_instanceTransforms, ivec2(1, instance_index), 0),\n            texelFetch(materialParams_instanceTransforms, ivec2(2, instance_index), 0),\n            texelFetch(materialParams_instanceTransforms, ivec2(3, instance_index), 0));\n        vec3 sk_p = (sk_m * vec4(getPosition().xyz, 1.0)).xyz;\n",
        );
    }
    if instanced {
        if lit {
            out.push_str("        material.worldNormal = normalize(getWorldFromModelNormalMatrix() * (mat3(sk_m[0].xyz, sk_m[1].xyz, sk_m[2].xyz) * (inverse(getWorldFromModelNormalMatrix()) * material.worldNormal)));\n");
        }
        out.push_str(
            "        material.worldPosition = getWorldFromModelMatrix() * vec4(sk_p, 1.0);\n",
        );
    }
    out.push_str("    }\n}\n");
    out
}

fn append_fragment_body(out: &mut String, material: &Value, compiled: &Compiled, mode: ShaderMode) {
    let model = resolve_shading_model(material);
    let blend = resolve_blending(material);
    let lit = model != "unlit";
    let color = if mode == ShaderMode::Mesh {
        ""
    } else {
        " * getColor()"
    };
    match compiled.slots.get("baseColor") {
        Some(base_slot) => out.push_str(&format!(
            "        vec3 sk_bc = max({base_slot}.rgb, vec3(0.0));\n        vec4 base = vec4(sk_bc, materialParams.baseColorFactor.a * {base_slot}.a){color};\n"
        )),
        None => out.push_str(&format!(
            "        vec4 base = materialParams.baseColorFactor{color};\n"
        )),
    }
    if let Some(opacity_slot) = compiled.slots.get("opacity") {
        out.push_str(&format!("        base.a *= sk_luma({opacity_slot}.rgb);\n"));
    }
    match compiled.slots.get("emissive") {
        Some(emissive_slot) => out.push_str(&format!(
            "        vec3 emi = max({emissive_slot}.rgb, vec3(0.0)) * materialParams.emissiveStrength;\n"
        )),
        None => out.push_str(
            "        vec3 emi = materialParams.emissiveFactor * materialParams.emissiveStrength;\n",
        ),
    }
    if lit && material.get("rim").is_some() {
        out.push_str("        float sk_nov = max(dot(shading_normal, shading_view), 0.0001);\n        emi += materialParams.rimColor * pow(max(1.0 - sk_nov, 0.0), max(materialParams.rimPower, 0.001));\n");
    }
    if blend == "fade" {
        out.push_str("        base.rgb *= base.a;\n");
    }
    if blend == "add" {
        out.push_str("        material.postLightingColor = vec4(base.a);\n");
    }
    if model == "subsurface" {
        out.push_str("        float sk_k = 1.0 - clamp(materialParams.diffuseTransmission, 0.0, 1.0);\n        base.rgb *= sk_k;\n        material.thickness = sk_k;\n        material.subsurfacePower = 12.234;\n        material.subsurfaceColor = materialParams.diffuseTransmissionColor;\n");
    }
    out.push_str(
        "        material.baseColor = base;\n        material.emissive = vec4(emi, 0.0);\n",
    );
    if lit {
        out.push_str("        material.roughness = materialParams.roughnessFactor;\n        material.metallic = materialParams.metallicFactor;\n");
    }
    if lit && material.get("transmission").is_some() {
        out.push_str("        material.transmission = materialParams.transmissionFactor;\n        material.ior = materialParams.ior;\n");
    }
}

fn build_fragment_section(material: &Value, compiled: &Compiled, mode: ShaderMode) -> String {
    let lit = resolve_shading_model(material) != "unlit";
    let bump = lit.then(|| compiled.slots.get("bump")).flatten();
    let mut out = String::from("fragment {\n");
    out.push_str(BASE);
    if compiled.noise {
        let needs_fbm = compiled.frag.contains("sk_fbm_acc(");
        if needs_fbm {
            out.push_str(NOISE_LATTICE);
        }
        out.push_str(NOISE_POST);
        if needs_fbm {
            out.push_str(NOISE_FBM);
        }
        if compiled.vertex_octaves {
            out.push_str(NOISE_TURBULENCE);
        }
    }
    if bump.is_some() {
        out.push_str(BUMP);
    }
    out.push_str("    void material(inout MaterialInputs material) {\n");
    if bump.is_none() {
        out.push_str("        prepareMaterial(material);\n");
    }
    if !compiled.frag.is_empty() {
        out.push_str(&compiled.frag);
        out.push('\n');
    }
    if let Some(bump_slot) = bump {
        out.push_str(&format!(
            "        float sk_h = dot({bump_slot}.rgb, SK_LUMA) * materialParams.bumpHeight;\n        material.normal = sk_bump(sk_h, getWorldPosition(), normalize(getWorldGeometricNormalVector()), getWorldTangentFrame());\n"
        ));
        out.push_str("        prepareMaterial(material);\n");
    }
    append_fragment_body(&mut out, material, compiled, mode);
    out.push_str("    }\n}\n");
    out
}

pub(crate) fn emit_material_source(
    name: &str,
    material: &Value,
    compiled: &Compiled,
    mode: ShaderMode,
    variants: SceneVariants,
) -> String {
    let lit = resolve_shading_model(material) != "unlit";
    let instanced = matches!(
        mode,
        ShaderMode::Instanced | ShaderMode::Motion | ShaderMode::MotionRandom
    );
    let mut out = build_material_header(name, material, compiled, mode, variants);
    if compiled.noise || instanced {
        out.push_str(&build_vertex_section(compiled, mode, lit));
    }
    out.push_str(&build_fragment_section(material, compiled, mode));
    out
}
