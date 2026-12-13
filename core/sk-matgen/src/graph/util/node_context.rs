use crate::graph::model::{GradientStop, GraphState, UvExpr};
use crate::graph::util::{find_f64, find_vec};
use crate::image::model::ImageSize;
use crate::image::util::find_image_size;
use serde_json::Value;
use std::cmp::Ordering;

pub(crate) fn format_param(index: usize, name: &str) -> String {
    format!("materialParams.n{index}_{name}")
}

pub(crate) fn find_input_str(node: &Value, key: &str) -> Option<String> {
    node.pointer(&format!("/inputs/{key}"))
        .and_then(Value::as_str)
        .map(String::from)
}

pub(crate) fn find_link(state: &GraphState<'_>, node: &Value, key: &str) -> Option<String> {
    let target = node.get("links")?.get(key)?.as_str()?;
    state.nodes.contains_key(target).then(|| target.to_string())
}

pub(crate) fn resolve_var(state: &GraphState<'_>, id: &str) -> String {
    match state.indices.get(id) {
        Some(index) => format!("n{index}"),
        None => "vec4(0.0)".to_string(),
    }
}

pub(crate) fn collect_stops(node: &Value) -> Vec<GradientStop> {
    let given = node
        .pointer("/inputs/gradient/stops")
        .and_then(Value::as_array);
    let mut stops = match given {
        Some(items) => items
            .iter()
            .map(|stop| GradientStop {
                position: stop.get("position").and_then(find_f64).unwrap_or(0.0),
                color: stop
                    .get("color")
                    .and_then(|color| find_vec(color, 3))
                    .unwrap_or_else(|| vec![0.0, 0.0, 0.0]),
            })
            .collect(),
        None => vec![
            GradientStop {
                position: 0.0,
                color: vec![0.0, 0.0, 0.0],
            },
            GradientStop {
                position: 1.0,
                color: vec![1.0, 1.0, 1.0],
            },
        ],
    };
    stops.sort_by(|left, right| {
        left.position
            .partial_cmp(&right.position)
            .unwrap_or(Ordering::Equal)
    });
    stops
}

pub(crate) fn find_transform(state: &GraphState<'_>, node: &Value) -> Option<usize> {
    let target = find_link(state, node, "transform")?;
    let node_type = state
        .nodes
        .get(&target)?
        .get("type")
        .and_then(Value::as_str);
    if node_type != Some("scenekit_transform") {
        return None;
    }
    state.indices.get(&target).copied()
}

pub(crate) fn apply_transform3(state: &GraphState<'_>, node: &Value, raw: &str) -> String {
    match find_transform(state, node) {
        Some(transform) => format!(
            "sk_xf3({raw}, {}, {}, {})",
            format_param(transform, "scale"),
            format_param(transform, "rotation"),
            format_param(transform, "translation")
        ),
        None => raw.to_string(),
    }
}

pub(crate) fn emit_uv(state: &mut GraphState<'_>, index: usize, node: &Value) -> UvExpr {
    state.uv0 = true;
    match find_transform(state, node) {
        Some(transform) => {
            state.code.push(format!(
                "        vec2 t{index} = sk_xf2(vec2(getUV0().x, 1.0 - getUV0().y), {}, {}, {});",
                format_param(transform, "scale"),
                format_param(transform, "rotation"),
                format_param(transform, "translation"),
            ));
            UvExpr {
                vec2: format!("vec2(t{index}.x, 1.0 - t{index}.y)"),
                x: format!("t{index}.x"),
            }
        }
        None => UvExpr {
            vec2: "getUV0()".to_string(),
            x: "getUV0().x".to_string(),
        },
    }
}

pub(crate) fn resolve_image_size(state: &mut GraphState<'_>, texture: u64) -> ImageSize {
    let uri = state
        .manifest
        .pointer(&format!("/textures/{texture}/source"))
        .and_then(Value::as_u64)
        .and_then(|source| state.manifest.pointer(&format!("/images/{source}/uri")))
        .and_then(Value::as_str)
        .map(String::from);
    let dimensions = match (&uri, state.root) {
        (Some(relative), Some(root)) => find_image_size(&root.join(relative)),
        _ => None,
    };
    match dimensions {
        Some(size) => size,
        None => {
            state.warnings.push(format!(
                "image size unknown for texture {texture} ({uri:?}); grouping by colour space only"
            ));
            ImageSize {
                width: 0,
                height: 0,
            }
        }
    }
}
