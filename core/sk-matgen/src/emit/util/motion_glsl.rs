use sk_core::motion::util::{
    PATH_STEP, SLOT_ATTRACT, SLOT_CURL_AXIS, SLOT_CURL_FOLLOW, SLOT_CURL_LIFE, SLOT_CURL_TIME,
    SLOT_GRID_COUNT, SLOT_GRID_SIZE, SLOT_MODULE_SCALE, SLOT_RANDOM_BASE, SLOT_RANDOM_OCTAVES,
    SLOT_RANDOM_OFFSETS, SLOT_RANDOM_POSITION, SLOT_RANDOM_ROTATION, TEXEL_BIRTH, TEXEL_GRID,
    TEXEL_ORIENTATION, TEXEL_PATH,
};
use sk_core::noise::perlin::Perlin;

const MOTION: &str = include_str!("../../glsl/motion.glsl");
const PERMUTATION_SIZE: usize = 256;

fn append_int_const(out: &mut String, name: &str, value: usize) {
    out.push_str(&format!("    const int {name} = {value};\n"));
}

fn append_float_const(out: &mut String, name: &str, value: f32) {
    out.push_str(&format!("    const highp float {name} = {value:?};\n"));
}

fn append_motion_constants(out: &mut String) {
    append_int_const(out, "SK_MO_GRID_SIZE", SLOT_GRID_SIZE);
    append_int_const(out, "SK_MO_GRID_COUNT", SLOT_GRID_COUNT);
    append_int_const(out, "SK_MO_MODULE_SCALE", SLOT_MODULE_SCALE);
    append_int_const(out, "SK_MO_ATTRACT", SLOT_ATTRACT);
    append_int_const(out, "SK_MO_CURL_TIME", SLOT_CURL_TIME);
    append_int_const(out, "SK_MO_CURL_LIFE", SLOT_CURL_LIFE);
    append_int_const(out, "SK_MO_CURL_FOLLOW", SLOT_CURL_FOLLOW);
    append_int_const(out, "SK_MO_CURL_AXIS", SLOT_CURL_AXIS);
    append_int_const(out, "SK_MO_RANDOM_POSITION", SLOT_RANDOM_POSITION);
    append_int_const(out, "SK_MO_RANDOM_ROTATION", SLOT_RANDOM_ROTATION);
    append_int_const(out, "SK_MO_RANDOM_BASE", SLOT_RANDOM_BASE);
    append_int_const(out, "SK_MO_RANDOM_OCTAVES", SLOT_RANDOM_OCTAVES);
    append_int_const(out, "SK_MO_RANDOM_OFFSETS", SLOT_RANDOM_OFFSETS);
    append_int_const(out, "SK_MO_TEXEL_GRID", TEXEL_GRID);
    append_int_const(out, "SK_MO_TEXEL_BIRTH", TEXEL_BIRTH);
    append_int_const(out, "SK_MO_TEXEL_ORIENTATION", TEXEL_ORIENTATION);
    append_int_const(out, "SK_MO_TEXEL_PATH", TEXEL_PATH);
    append_float_const(out, "SK_MO_STEP", PATH_STEP);
    append_float_const(out, "SK_MO_PI", std::f32::consts::PI);
    append_float_const(out, "SK_MO_TAU", std::f32::consts::TAU);
    append_float_const(
        out,
        "SK_MO_RADIANS_PER_DEGREE",
        std::f32::consts::PI / 180.0,
    );
}

pub(crate) fn build_motion_library() -> String {
    let perlin = Perlin::new(0);
    let permutation: Vec<String> = perlin.permutation()[..PERMUTATION_SIZE]
        .iter()
        .map(u8::to_string)
        .collect();
    let mut out = String::from("    precision highp float;\n    precision highp int;\n");
    out.push_str(&format!(
        "    const int SK_MO_PERM[{PERMUTATION_SIZE}] = int[{PERMUTATION_SIZE}]({});\n",
        permutation.join(", ")
    ));
    append_motion_constants(&mut out);
    out.push_str(MOTION);
    out
}
