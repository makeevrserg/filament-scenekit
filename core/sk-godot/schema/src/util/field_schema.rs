use crate::model::ParamSchema;
use godot::builtin::Vector3;

const FIELD_SHAPES: [&str; 3] = ["sphere", "linear", "random"];

fn build_random_shape_schema(schema: ParamSchema) -> ParamSchema {
    schema
        .with_options("shape/randomMode", &["random", "noise"], "noise")
        .with_int("shape/seed", 123456, "0,16777215,1")
        .with_float("shape/scale", 1.0)
        .with_vec3("shape/relativeScale", Vector3::new(100.0, 100.0, 100.0))
        .with_float("shape/animationSpeed", 0.0)
        .with_float("shape/loopPeriod", 0.0)
        .with_options("shape/drive", &["auto", "manual"], "auto")
        .with_float("shape/phase", 0.0)
        .with_float("shape/timeScale", 0.01)
        .with_text("shape/space", "field")
        .with_bool("shape/randomizedSamplePositions", false)
        .with_int("shape/samplePositionSeed", 123456, "0,16777215,1")
        .with_float("shape/colorShift", 10.0)
        .with_text("shape/colorAlpha", "none")
        .with_text("shape/noise/type", "perlin")
        .with_int("shape/noise/octaves", 1, "1,16,1")
        .with_float("shape/noise/omega", 1.0)
        .with_float("shape/noise/lacunarity", 2.0)
        .with_float("shape/noise/distortion", 1.5)
        .with_float("shape/noise/sharpness", 8.0)
        .with_float("shape/noise/frequency", 1.0)
        .with_float("shape/noise/variance", 1.0)
        .with_float("shape/noise/offset", 1.0)
        .with_float("shape/noise/gain", 2.0)
        .with_float("shape/noise/density", 0.7)
        .with_float("shape/noise/radius", 0.7)
        .with_float("shape/noise/softness", 0.5)
}

pub fn select_field_schema(shape: &str) -> ParamSchema {
    let schema = ParamSchema::new();
    match shape {
        "linear" => schema
            .with_float("shape/length", 1.0)
            .with_options("shape/axis", &["x", "y", "z"], "x")
            .with_text("shape/space", "field"),
        "random" => build_random_shape_schema(schema),
        _ => schema.with_float("shape/radius", 1.0),
    }
}

pub fn select_field_all() -> ParamSchema {
    FIELD_SHAPES
        .iter()
        .fold(ParamSchema::new(), |merged, name| {
            merged.merged(&select_field_schema(name))
        })
}
