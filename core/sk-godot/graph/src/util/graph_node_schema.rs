use sk_godot_schema::model::ParamSchema;

const GRAPH_NODE_TYPES: [&str; 15] = [
    "input",
    "value",
    "result",
    "formula",
    "range",
    "math",
    "mix",
    "steps",
    "compare",
    "threshold",
    "switch",
    "counter",
    "toggle",
    "smooth",
    "property",
];

pub(crate) fn select_graph_node_schema(node_type: &str) -> ParamSchema {
    let schema = ParamSchema::new();
    match node_type {
        "value" => schema.with_float("value", 0.0),
        "formula" => {
            schema
                .with_text("expression", "")
                .with_options("output", &["number", "bool"], "number")
        }
        "range" => schema
            .with_float("inMin", 0.0)
            .with_float("inMax", 1.0)
            .with_float("outMin", 0.0)
            .with_float("outMax", 1.0)
            .with_float("outputMin", 0.0)
            .with_float("outputMax", 1.0)
            .with_bool("clamp", false),
        "math" => schema
            .with_options(
                "op",
                &["add", "sub", "mul", "div", "min", "max", "abs", "pow"],
                "add",
            )
            .with_float("a", 0.0)
            .with_float("b", 0.0),
        "mix" => schema
            .with_float("a", 0.0)
            .with_float("b", 1.0)
            .with_float("t", 0.5),
        "steps" => schema.with_float("steps", 4.0),
        "compare" => schema
            .with_options("op", &["ge", "gt", "le", "lt"], "ge")
            .with_float("a", 0.0)
            .with_float("b", 0.0),
        "threshold" => schema.with_float("threshold", 0.5),
        "switch" => schema
            .with_bool("condition", false)
            .with_float("on", 1.0)
            .with_float("off", 0.0),
        "smooth" => schema
            .with_options("mode", &["tween", "spring", "stepped"], "tween")
            .with_float("duration", 1.0)
            .with_float("stiffness", 100.0)
            .with_float("damping", 10.0)
            .with_float("mass", 1.0)
            .with_float("steps", 4.0),
        _ => schema,
    }
}

pub(crate) fn select_graph_node_all() -> ParamSchema {
    GRAPH_NODE_TYPES
        .iter()
        .fold(ParamSchema::new(), |merged, name| {
            merged.merged(&select_graph_node_schema(name))
        })
}
