use crate::emit::model::SceneVariants;
use crate::emit::util::{format_uniform_decl, format_variant_filter};
use crate::graph::model::Compiled;

const FLOW_PARAMS: [&str; 5] = [
    "baseColorFactor",
    "metallicFactor",
    "roughnessFactor",
    "emissiveFactor",
    "emissiveStrength",
];

fn build_flow_params(compiled: &Compiled) -> String {
    let mut params: Vec<String> = compiled
        .surface
        .iter()
        .filter(|uniform| FLOW_PARAMS.contains(&uniform.name.as_str()))
        .map(format_uniform_decl)
        .collect();
    for param_name in ["pulseCount", "pulseLength", "pulseTail", "pulseSpread"] {
        params.push(format!("        {{ type : float, name : {param_name} }}"));
    }
    params.push(
        "        { type : sampler2d, format : float, precision : high, name : pulses }".to_string(),
    );
    params.join(",\n")
}

pub(crate) fn emit_flow_source(
    name: &str,
    compiled: &Compiled,
    variants: SceneVariants,
) -> String {
    let filter = format_variant_filter(variants, true);
    let params = build_flow_params(compiled);
    let has_emissive = compiled
        .surface
        .iter()
        .any(|uniform| uniform.name == "emissiveFactor");
    let emissive = if has_emissive {
        "materialParams.emissiveFactor * materialParams.emissiveStrength"
    } else {
        "vec3(0.0)"
    };
    format!(
        "material {{
    name : {name},
    shadingModel : lit,
    blending : opaque,
    culling : back,
    variantFilter : {filter},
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
"
    )
}
