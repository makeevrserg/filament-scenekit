use godot::builtin::{GString, VarDictionary, vdict};

pub(crate) fn build_cloner_generator(
    id: &GString,
    uid: &GString,
    name: &GString,
    cloner: &VarDictionary,
) -> VarDictionary {
    let values = vdict! {
        "angle" => 25.7,
        "move" => 0.12,
        "scale" => 0.02,
        "tropism" => 0.05,
        "randomness" => 0,
        "seed" => 1337,
        "moveMultiplier" => 0.9,
        "angleMultiplier" => 1,
        "scaleMultiplier" => 0.8,
        "growAngle" => true,
        "growScale" => true,
        "growMove" => true,
    };
    let curve = vdict! { "type" => "catmull_rom", "subdivisions" => 4, "tension" => 0.5 };
    let render = vdict! {
        "mode" => "sweep",
        "radial" => 6,
        "capEnds" => true,
        "capStyle" => "flat",
        "start" => 0,
        "end" => 1,
        "offset" => 0,
    };
    vdict! {
        "id" => id,
        "uuid" => uid,
        "name" => name,
        "kind" => "cloner",
        "premise" => "F",
        "rules" => "",
        "contextIgnore" => "",
        "growth" => 5,
        "values" => &values,
        "curve" => &curve,
        "render" => &render,
        "cloner" => cloner,
    }
}
