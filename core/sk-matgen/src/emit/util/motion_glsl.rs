use sk_core::motion::util::{
    PATH_STEP, SLOT_ATTRACT, SLOT_CURL_AXIS, SLOT_CURL_FOLLOW, SLOT_CURL_LIFE, SLOT_CURL_TIME,
    SLOT_GRID_COUNT, SLOT_GRID_SIZE, SLOT_MODULE_SCALE, SLOT_RANDOM_BASE, SLOT_RANDOM_OCTAVES,
    SLOT_RANDOM_OFFSETS, SLOT_RANDOM_POSITION, SLOT_RANDOM_ROTATION, TEXEL_BIRTH, TEXEL_GRID,
    TEXEL_ORIENTATION, TEXEL_PATH, UNIFORM_SLOTS,
};
use sk_core::noise::perlin::Perlin;

const MOTION: &str = include_str!("../../glsl/motion.glsl");
const MOTION_RANDOM: &str = include_str!("../../glsl/motion_random.glsl");
const PERMUTATION_WORDS: usize = 64;

fn append_int_const(out: &mut String, name: &str, value: usize) {
    out.push_str(&format!("    const int {name} = {value};\n"));
}

fn append_float_const(out: &mut String, name: &str, value: f32) {
    out.push_str(&format!("    const highp float {name} = {value:?};\n"));
}

fn append_motion_constants(out: &mut String, has_curl: bool) {
    append_int_const(out, "SK_MO_GRID_SIZE", SLOT_GRID_SIZE);
    append_int_const(out, "SK_MO_GRID_COUNT", SLOT_GRID_COUNT);
    append_int_const(out, "SK_MO_MODULE_SCALE", SLOT_MODULE_SCALE);
    append_int_const(out, "SK_MO_RANDOM_POSITION", SLOT_RANDOM_POSITION);
    append_int_const(out, "SK_MO_RANDOM_ROTATION", SLOT_RANDOM_ROTATION);
    append_int_const(out, "SK_MO_RANDOM_BASE", SLOT_RANDOM_BASE);
    append_int_const(out, "SK_MO_RANDOM_OCTAVES", SLOT_RANDOM_OCTAVES);
    append_int_const(out, "SK_MO_RANDOM_OFFSETS", SLOT_RANDOM_OFFSETS);
    append_int_const(out, "SK_MO_TEXEL_GRID", TEXEL_GRID);
    append_int_const(out, "SK_MO_TEXEL_ORIENTATION", TEXEL_ORIENTATION);
    append_float_const(
        out,
        "SK_MO_RADIANS_PER_DEGREE",
        std::f32::consts::PI / 180.0,
    );
    if has_curl {
        append_int_const(out, "SK_MO_ATTRACT", SLOT_ATTRACT);
        append_int_const(out, "SK_MO_CURL_TIME", SLOT_CURL_TIME);
        append_int_const(out, "SK_MO_CURL_LIFE", SLOT_CURL_LIFE);
        append_int_const(out, "SK_MO_CURL_FOLLOW", SLOT_CURL_FOLLOW);
        append_int_const(out, "SK_MO_CURL_AXIS", SLOT_CURL_AXIS);
        append_int_const(out, "SK_MO_TEXEL_BIRTH", TEXEL_BIRTH);
        append_int_const(out, "SK_MO_TEXEL_PATH", TEXEL_PATH);
        append_float_const(out, "SK_MO_STEP", PATH_STEP);
        append_float_const(out, "SK_MO_PI", std::f32::consts::PI);
        append_float_const(out, "SK_MO_TAU", std::f32::consts::TAU);
    }
}

pub(crate) fn build_motion_library(has_curl: bool) -> String {
    let perlin = Perlin::new(0);
    let perm = perlin.permutation();
    let packed: Vec<String> = (0..PERMUTATION_WORDS)
        .map(|word| {
            let base = word * 4;
            let value = u32::from(perm[base])
                | (u32::from(perm[base + 1]) << 8)
                | (u32::from(perm[base + 2]) << 16)
                | (u32::from(perm[base + 3]) << 24);
            format!("{value}u")
        })
        .collect();
    let mut out = String::from("    precision highp float;\n    precision highp int;\n");
    out.push_str(&format!(
        "    const uint SK_MO_PERM[{PERMUTATION_WORDS}] = uint[{PERMUTATION_WORDS}]({});\n",
        packed.join(", ")
    ));
    append_motion_constants(&mut out, has_curl);
    out.push_str(if has_curl { MOTION } else { MOTION_RANDOM });
    out
}

pub(crate) fn build_motion_pass_source(name: &str, has_curl: bool) -> String {
    format!(
        "material {{
    name : {name},
    shadingModel : unlit,
    vertexDomain : device,
    blending : opaque,
    culling : none,
    depthWrite : false,
    depthCulling : false,
    shadowMultiplier : false,
    flipUV : false,
    variantFilter : [ skinning, stereo, shadowReceiver, vsm, ssr, fog, motionVectors ],
    parameters : [
        {{ type : sampler2d, format : float, precision : high, name : instanceTransforms }},
        {{ type : float4[{UNIFORM_SLOTS}], name : motion, precision : high }}
    ],
    outputs : [
        {{ name : skMatrix, target : color, type : float4, precision : high, location : 0 }}
    ]
}}
vertex {{
    void materialVertex(inout MaterialVertexInputs material) {{}}
}}
fragment {{
    #define FILAMENT_WORKAROUND_BYPASS_FRAG_OUTPUT_COPY
{library}
    void material(inout MaterialInputs material) {{
        prepareMaterial(material);
        ivec2 sk_texel = ivec2(gl_FragCoord.xy);
        output_skMatrix = sk_motion_matrix(sk_texel.y)[sk_texel.x];
    }}
}}
",
        library = build_motion_library(has_curl)
    )
}
