use crate::graph::{Compiled, Uniform};
use crate::Kind;
use serde_json::Value;

const BASE: &str = include_str!("glsl/base.glsl");
const NOISE_LATTICE: &str = include_str!("glsl/noise_lattice.glsl");
const NOISE_FBM: &str = include_str!("glsl/noise.glsl");
const NOISE_OCTAVE: &str = include_str!("glsl/noise_octave.glsl");
const NOISE_TURBULENCE: &str = include_str!("glsl/noise_turbulence.glsl");
const BUMP: &str = include_str!("glsl/bump.glsl");
const MOTION: &str = include_str!("glsl/motion.glsl");
const PERMUTATION_SIZE: usize = 256;
const VARIANT_FILTER: &str = "[ skinning, stereo ]";

pub fn shading_model(m: &Value) -> &'static str {
    if m.get("materialType").and_then(Value::as_str) != Some("lit") {
        return "unlit";
    }
    if m.get("transmission").is_none() && m.get("diffuseTransmission").is_some() {
        return "subsurface";
    }
    "lit"
}

pub fn blending(m: &Value) -> &'static str {
    match m.get("alphaMode").and_then(Value::as_str) {
        Some("blend") => "fade",
        Some("add") => "add",
        Some("masked") | Some("mask") => "masked",
        _ => "opaque",
    }
}

fn decl(u: &Uniform) -> String {
    let precision = if u.high { ", precision : high" } else { "" };
    format!("        {{ type : {}, name : {}{} }}", u.ty.mat(), u.name, precision)
}

fn ident(id: &str) -> String {
    id.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

fn mediump_lattice() -> String {
    format!("    precision mediump float;\n    precision mediump int;\n{}    precision highp float;\n    precision highp int;\n", [NOISE_LATTICE, NOISE_OCTAVE].concat().replace("sk_", "skm_"))
}

fn build_motion_library() -> String {
    use sk_core::motion;
    let permutation: Vec<String> = sk_core::Perlin::default().permutation()[..PERMUTATION_SIZE].iter().map(u8::to_string).collect();
    let ints = [
        ("SK_MO_GRID_SIZE", motion::SLOT_GRID_SIZE),
        ("SK_MO_GRID_COUNT", motion::SLOT_GRID_COUNT),
        ("SK_MO_MODULE_SCALE", motion::SLOT_MODULE_SCALE),
        ("SK_MO_ATTRACT", motion::SLOT_ATTRACT),
        ("SK_MO_CURL_TIME", motion::SLOT_CURL_TIME),
        ("SK_MO_CURL_LIFE", motion::SLOT_CURL_LIFE),
        ("SK_MO_CURL_FOLLOW", motion::SLOT_CURL_FOLLOW),
        ("SK_MO_CURL_AXIS", motion::SLOT_CURL_AXIS),
        ("SK_MO_RANDOM_POSITION", motion::SLOT_RANDOM_POSITION),
        ("SK_MO_RANDOM_ROTATION", motion::SLOT_RANDOM_ROTATION),
        ("SK_MO_RANDOM_BASE", motion::SLOT_RANDOM_BASE),
        ("SK_MO_RANDOM_OCTAVES", motion::SLOT_RANDOM_OCTAVES),
        ("SK_MO_RANDOM_OFFSETS", motion::SLOT_RANDOM_OFFSETS),
        ("SK_MO_TEXEL_GRID", motion::TEXEL_GRID),
        ("SK_MO_TEXEL_BIRTH", motion::TEXEL_BIRTH),
        ("SK_MO_TEXEL_ORIENTATION", motion::TEXEL_ORIENTATION),
        ("SK_MO_TEXEL_PATH", motion::TEXEL_PATH),
    ];
    let floats = [
        ("SK_MO_STEP", motion::PATH_STEP),
        ("SK_MO_PI", std::f32::consts::PI),
        ("SK_MO_TAU", std::f32::consts::TAU),
        ("SK_MO_RADIANS_PER_DEGREE", std::f32::consts::PI / 180.0),
    ];
    let mut out = String::from("    precision highp float;\n    precision highp int;\n");
    out.push_str(&format!("    const int SK_MO_PERM[{PERMUTATION_SIZE}] = int[{PERMUTATION_SIZE}]({});\n", permutation.join(", ")));
    for (name, value) in ints {
        out.push_str(&format!("    const int {name} = {value};\n"));
    }
    for (name, value) in floats {
        out.push_str(&format!("    const highp float {name} = {value:?};\n"));
    }
    out.push_str(MOTION);
    out
}

pub fn build_shader_name(file: &str) -> String {
    format!("sk_{}", ident(file))
}

pub fn source(name: &str, m: &Value, c: &Compiled, kind: Kind) -> String {
    let model = shading_model(m);
    let blend = blending(m);
    let lit = model != "unlit";
    let moving = kind == Kind::Motion;
    let instanced = kind == Kind::Instanced || moving;
    let color = if kind == Kind::Mesh { "" } else { " * getColor()" };
    let vertex_noise = !c.vtx.is_empty();
    let bump = if lit { c.slots.get("bump") } else { None };

    let mut head: Vec<String> = Vec::new();
    head.push(format!("    name : {},", name));
    head.push(format!("    shadingModel : {},", model));
    head.push(format!("    blending : {},", blend));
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
    head.push(format!("    variantFilter : {VARIANT_FILTER},"));
    if m.get("doubleSided").and_then(Value::as_bool) == Some(true) {
        head.push("    doubleSided : true,".to_string());
    }
    if model == "unlit" {
        head.push("    shadowMultiplier : false,".to_string());
    }
    head.push("    flipUV : false,".to_string());
    if instanced {
        head.push("    instanced : true,".to_string());
    }
    if lit && m.get("transmission").is_some() {
        head.push("    refractionMode : screenspace,".to_string());
        head.push("    refractionType : thin,".to_string());
    }
    let mut requires: Vec<&str> = Vec::new();
    if kind != Kind::Mesh {
        requires.push("color");
    }
    if c.uv0 {
        requires.push("uv0");
    }
    if !requires.is_empty() {
        head.push(format!("    requires : [ {} ],", requires.join(", ")));
    }
    if c.noise {
        let mut vars = vec!["{ name : skPos, precision : high }".to_string()];
        if vertex_noise {
            vars.push("{ name : skVtx, precision : high }".to_string());
        }
        head.push(format!("    variables : [ {} ],", vars.join(", ")));
    }
    let mut params: Vec<String> = c.surface.iter().chain(c.nodes.iter()).map(decl).collect();
    for g in &c.groups {
        params.push(format!(
            "        {{ type : sampler2dArray, format : float, precision : high, name : {} }}",
            g.sampler
        ));
    }
    if instanced {
        params.push("        { type : sampler2d, format : float, precision : high, name : instanceTransforms }".to_string());
    }
    if moving {
        params.push(format!("        {{ type : float4[{}], name : motion, precision : high }}", sk_core::motion::UNIFORM_SLOTS));
    }
    head.push(format!("    parameters : [\n{}\n    ]", params.join(",\n")));

    let mut out = String::new();
    out.push_str("material {\n");
    out.push_str(&head.join("\n"));
    out.push_str("\n}\n");

    if c.noise || instanced {
        out.push_str("vertex {\n");
        if vertex_noise {
            out.push_str(BASE);
            out.push_str(NOISE_LATTICE);
            out.push_str(NOISE_FBM);
            if c.vertex_octaves {
                out.push_str(&mediump_lattice());
            }
        }
        if moving {
            out.push_str(&build_motion_library());
        }
        out.push_str("    void materialVertex(inout MaterialVertexInputs material) {\n");
        if c.noise {
            out.push_str("        material.skPos = vec4(getPosition().xyz, 0.0);\n");
        }
        if vertex_noise {
            out.push_str("        material.skVtx = vec4(0.0);\n");
            for l in &c.vtx {
                out.push_str(l);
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
            out.push_str("        material.worldPosition = getWorldFromModelMatrix() * vec4(sk_p, 1.0);\n");
        }
        out.push_str("    }\n}\n");
    }

    out.push_str("fragment {\n");
    out.push_str(BASE);
    if c.noise {
        out.push_str(NOISE_LATTICE);
        out.push_str(NOISE_FBM);
        if c.vertex_octaves {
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
    if !c.frag.is_empty() {
        out.push_str(&c.frag);
        out.push('\n');
    }
    if let Some(b) = bump {
        out.push_str(&format!(
            "        float sk_h = dot({}.rgb, SK_LUMA) * materialParams.bumpHeight;\n        material.normal = sk_bump(sk_h, getWorldPosition(), normalize(getWorldGeometricNormalVector()), getWorldTangentFrame());\n",
            b
        ));
    }
    if bump.is_some() {
        out.push_str("        prepareMaterial(material);\n");
    }
    match c.slots.get("baseColor") {
        Some(b) => out.push_str(&format!(
            "        vec3 sk_bc = max({b}.rgb, vec3(0.0));\n        vec4 base = vec4(sk_bc, materialParams.baseColorFactor.a * {b}.a){color};\n",
            b = b,
            color = color
        )),
        None => out.push_str(&format!("        vec4 base = materialParams.baseColorFactor{};\n", color)),
    }
    if let Some(o) = c.slots.get("opacity") {
        out.push_str(&format!("        base.a *= sk_luma({}.rgb);\n", o));
    }
    match c.slots.get("emissive") {
        Some(e) => out.push_str(&format!(
            "        vec3 emi = max({}.rgb, vec3(0.0)) * materialParams.emissiveStrength;\n",
            e
        )),
        None => out.push_str("        vec3 emi = materialParams.emissiveFactor * materialParams.emissiveStrength;\n"),
    }
    if lit && m.get("rim").is_some() {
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
    out.push_str("        material.baseColor = base;\n        material.emissive = vec4(emi, 0.0);\n");
    if lit {
        out.push_str("        material.roughness = materialParams.roughnessFactor;\n        material.metallic = materialParams.metallicFactor;\n");
    }
    if lit && m.get("transmission").is_some() {
        out.push_str("        material.transmission = materialParams.transmissionFactor;\n        material.ior = materialParams.ior;\n");
    }
    out.push_str("    }\n}\n");
    out
}

const FLOW_PARAMS: [&str; 5] = ["baseColorFactor", "metallicFactor", "roughnessFactor", "emissiveFactor", "emissiveStrength"];

pub fn flow_source(name: &str, c: &Compiled) -> String {
    let mut params: Vec<String> = c.surface.iter().filter(|u| FLOW_PARAMS.contains(&u.name.as_str())).map(decl).collect();
    for name in ["pulseCount", "pulseLength", "pulseTail", "pulseSpread"] {
        params.push(format!("        {{ type : float, name : {} }}", name));
    }
    params.push("        { type : sampler2d, format : float, precision : high, name : pulses }".to_string());
    let has = |name: &str| c.surface.iter().any(|u| u.name == name);
    let emissive = if has("emissiveFactor") { "materialParams.emissiveFactor * materialParams.emissiveStrength" } else { "vec3(0.0)" };
    format!(
        "material {{
    name : {name},
    shadingModel : lit,
    blending : opaque,
    culling : back,
    variantFilter : {VARIANT_FILTER},
    flipUV : false,
    requires : [ color, custom0 ],
    variables : [ {{ name : flow, precision : high }} ],
    parameters : [
{params}
    ]
}}
vertex {{
    void materialVertex(inout MaterialVertexInputs material) {{
        material.flow = getCustom0();
    }}
}}
fragment {{
    void material(inout MaterialInputs material) {{
        prepareMaterial(material);
        vec4 flow = variable_flow;
        float sk_length = max(materialParams.pulseLength, 0.0001);
        float sk_tail = max(materialParams.pulseTail, 0.0001);
        int sk_count = int(materialParams.pulseCount + 0.5);
        vec3 glow = vec3(0.0);
        float lit = 0.0;
        for (int i = 0; i < sk_count; i++) {{
            vec4 head = texelFetch(materialParams_pulses, ivec2(0, i), 0);
            if (head.y < flow.y - materialParams.pulseSpread || head.y >= flow.z + materialParams.pulseSpread) continue;
            float d = flow.x - head.x;
            float m = (1.0 - smoothstep(0.0, sk_length, d)) * (1.0 - smoothstep(0.0, sk_tail, -d));
            if (m > 0.0) {{
                glow += texelFetch(materialParams_pulses, ivec2(1, i), 0).xyz * m;
                lit = max(lit, m);
            }}
        }}
        vec4 base = materialParams.baseColorFactor;
        material.baseColor = mix(base * getColor(), base, lit);
        material.metallic = materialParams.metallicFactor;
        material.roughness = materialParams.roughnessFactor;
        material.emissive = vec4({emissive} * (1.0 - lit) + glow, 0.0);
    }}
}}
",
        name = name,
        params = params.join(",\n"),
        emissive = emissive
    )
}
