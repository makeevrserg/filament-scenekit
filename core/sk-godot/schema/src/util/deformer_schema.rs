use crate::model::ParamSchema;
use godot::builtin::Vector3;

pub fn select_bend_schema() -> ParamSchema {
    ParamSchema::new()
        .with_bool_path("params/enabled", true, "enabled")
        .with_vec3("params/size", Vector3::new(8.0, 8.0, 8.0))
        .with_options(
            "params/alignment",
            &["posX", "negX", "posY", "negY", "posZ", "negZ"],
            "posY",
        )
        .with_options("params/mode", &["limited", "unlimited"], "limited")
        .with_float("params/strength", 0.0)
        .with_float("params/angle", 0.0)
        .with_bool("params/keepLength", true)
        .with_options("params/origin", &["bottom", "center", "top"], "bottom")
}
