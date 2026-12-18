use crate::model::ParamSchema;
use godot::builtin::{Vector3, Vector3i};

const CLONER_MODES: [&str; 3] = ["grid", "radial", "modules"];

pub fn select_cloner_schema(distribution: &str) -> ParamSchema {
    let schema = ParamSchema::new();
    match distribution {
        "radial" => schema
            .with_int_path(
                "cloner/distribution/radial_count",
                6,
                "1,100000,1,or_greater",
                "cloner/distribution/count",
            )
            .with_float("cloner/distribution/radius", 1.0)
            .with_options("cloner/distribution/plane", &["xz", "xy", "zy"], "xz")
            .with_float("cloner/distribution/start", 0.0)
            .with_float("cloner/distribution/end", 360.0)
            .with_bool("cloner/distribution/align", false),
        "modules" => schema
            .with_text("cloner/distribution/generator", "")
            .with_packed_strings("cloner/distribution/symbols")
            .with_int_path(
                "cloner/distribution/modules_count",
                1,
                "1,100000,1,or_greater",
                "cloner/distribution/count",
            )
            .with_int("cloner/distribution/seed", 0, "0,16777215,1"),
        _ => schema
            .with_vec3i("cloner/distribution/count", Vector3i::new(1, 1, 1))
            .with_vec3("cloner/distribution/size", Vector3::ZERO),
    }
}

pub fn select_cloner_all() -> ParamSchema {
    CLONER_MODES
        .iter()
        .fold(ParamSchema::new(), |merged, mode| {
            merged.merged(&select_cloner_schema(mode))
        })
}
