use godot::builtin::{Color, Vector3};
use sk_godot_schema::model::ParamSchema;

const MAT_NODE_TYPES: [&str; 9] = [
    "scenekit_color",
    "scenekit_image",
    "scenekit_gradient_generator",
    "scenekit_gradient",
    "mix",
    "scenekit_range",
    "scenekit_color_correction",
    "scenekit_noise",
    "scenekit_transform",
];

fn build_noise_schema(schema: ParamSchema) -> ParamSchema {
    schema
        .with_options("noiseType", &["perlin", "turbulence"], "perlin")
        .with_float("power", 1.0)
        .with_float("octaves", 1.0)
        .with_float("omega", 0.5)
        .with_float("lacunarity", 2.0)
        .with_float("gamma", 1.0)
        .with_float("contrast", 0.0)
        .with_float("invert", 0.0)
        .with_float("seed", 0.0)
        .with_float("phase", 0.0)
        .with_float("loopCells", 1.0)
        .with_float("vertexOctaves", 0.0)
}

pub(crate) fn select_mat_node_schema(node_type: &str) -> ParamSchema {
    let schema = ParamSchema::new();
    match node_type {
        "scenekit_image" => schema
            .with_resource("texture", "Texture2D")
            .with_options("colorSpace", &["srgb", "linear"], "srgb")
            .with_options("aspect", &["stretch", "fit", "fill"], "stretch")
            .with_options("borderMode", &["wrap", "clamp", "mirror"], "wrap")
            .with_float("power", 1.0)
            .with_float("invert", 0.0),
        "scenekit_gradient_generator" => schema
            .with_options("gradientType", &["linear", "radial", "polygonal"], "linear")
            .with_options("repetitionMode", &["clamp", "mirror"], "clamp")
            .with_float("repetition", 1.0)
            .with_float("gamma", 1.0)
            .with_float("invert", 0.0)
            .with_float("polygonSides", 5.0),
        "scenekit_gradient" => schema
            .with_resource("gradient", "Gradient")
            .with_options_path(
                "interpolation",
                &["linear", "smooth"],
                "linear",
                "gradient/interpolation",
            ),
        "mix" => schema
            .with_float("mix", 1.0)
            .with_options("blend", &["mix", "multiply"], "mix")
            .with_color("bg", Color::WHITE)
            .with_color("fg", Color::WHITE),
        "scenekit_range" => schema
            .with_float("inputMin", 0.0)
            .with_float("inputMax", 1.0)
            .with_float("outputMin", 0.0)
            .with_float("outputMax", 1.0)
            .with_bool("clamp", false)
            .with_options("interpolation", &["linear", "smoothstep"], "linear"),
        "scenekit_color_correction" => schema
            .with_float("brightness", 1.0)
            .with_float("contrast", 0.0)
            .with_float("gamma", 1.0)
            .with_float("gain", 1.0)
            .with_float("exposure", 0.0)
            .with_float("hue", 0.0)
            .with_float("saturation", 1.0)
            .with_float("invert", 0.0)
            .with_float("mask", 1.0),
        "scenekit_noise" => build_noise_schema(schema),
        "scenekit_transform" => schema
            .with_options("pivot", &["center"], "center")
            .with_vec3("scale", Vector3::ONE)
            .with_vec3("rotation", Vector3::ZERO)
            .with_vec3("translation", Vector3::ZERO),
        _ => schema.with_color("color", Color::WHITE),
    }
}

pub(crate) fn select_mat_node_all() -> ParamSchema {
    MAT_NODE_TYPES
        .iter()
        .fold(ParamSchema::new(), |merged, name| {
            merged.merged(&select_mat_node_schema(name))
        })
}
