use crate::model::ParamSchema;
use godot::builtin::Vector3;

const EFFECTOR_TYPES: [&str; 6] = ["plain", "random", "attract", "pushApart", "curl", "step"];

fn build_plain_schema(schema: ParamSchema) -> ParamSchema {
    schema
        .with_float("params/strength", 1.0)
        .with_vec3("params/position", Vector3::ZERO)
        .with_vec3("params/rotation", Vector3::ZERO)
        .with_float("params/scale", 0.0)
}

fn build_curl_schema(schema: ParamSchema) -> ParamSchema {
    schema
        .with_options("params/mode", &["stream", "loop", "fromTarget"], "stream")
        .with_float("params/scale", 1.0)
        .with_int("params/seed", 0, "0,1000000,1")
        .with_int("params/octaves", 1, "1,8,1")
        .with_float("params/roughness", 0.0)
        .with_float("params/travel", 1.0)
        .with_float("params/loopPeriod", 5.0)
        .with_float("params/timeScale", 1.0)
        .with_options("params/drive", &["auto", "manual"], "auto")
        .with_float("params/phase", 0.0)
        .with_int("params/lapsMin", 1, "0,64,1")
        .with_int("params/lapsMax", 1, "0,64,1")
        .with_float("params/follow", 1.0)
        .with_float("params/align", 0.0)
        .with_options(
            "params/alignAxis",
            &["+x", "-x", "+y", "-y", "+z", "-z"],
            "+y",
        )
        .with_float("params/life", 1.0)
        .with_float("params/birthSpread", 1.0)
        .with_float("params/fadeIn", 0.0)
        .with_float("params/fadeOut", 0.0)
        .with_float("params/phaseSpread", 1.0)
}

pub fn select_effector_schema(effector_type: &str) -> ParamSchema {
    let schema = ParamSchema::new();
    match effector_type {
        "random" => build_plain_schema(schema)
            .with_float("params/noise/scale", 1.0)
            .with_float("params/noise/evolution", 0.0)
            .with_int("params/noise/octaves", 1, "1,8,1")
            .with_int("params/noise/loopCells", 1, "1,16,1"),
        "attract" => schema
            .with_float("params/strength", 1.0)
            .with_vec3("params/point", Vector3::ZERO)
            .with_node("params/target")
            .with_float("params/spread", 0.0),
        "pushApart" => schema
            .with_options("params/mode", &["fromTarget"], "fromTarget")
            .with_float("params/strength", 1.0)
            .with_float("params/distance", 0.5)
            .with_vec3("params/point", Vector3::ZERO)
            .with_node("params/target"),
        "curl" => build_curl_schema(schema),
        _ => build_plain_schema(schema),
    }
}

pub fn select_effector_all() -> ParamSchema {
    EFFECTOR_TYPES
        .iter()
        .fold(ParamSchema::new(), |merged, name| {
            merged.merged(&select_effector_schema(name))
        })
}
