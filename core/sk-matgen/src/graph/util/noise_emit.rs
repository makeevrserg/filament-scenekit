use crate::graph::model::GraphState;
use crate::graph::util::{apply_transform3, find_f64, find_input_str, find_link, format_param};
use serde_json::Value;
use std::ops::Add as _;

const NOISE_DEFAULT_OCTAVES: i64 = 5;
const MAX_OCTAVES: i64 = 16;
const VERTEX_COMPONENTS: [&str; 4] = ["x", "y", "z", "w"];

fn is_animated(manifest: &Value, node: &str, input: &str) -> bool {
    let path = format!("nodes/{node}/inputs/{input}");
    ["timelines", "bindingsGraph", "scene"].iter().any(|key| {
        manifest
            .get(*key)
            .is_some_and(|section| section.to_string().contains(&path))
    })
}

fn find_static_octaves(state: &GraphState<'_>, id: &str, node: &Value, input: &str) -> Option<i64> {
    if find_link(state, node, input).is_some() || is_animated(state.manifest, id, input) {
        return None;
    }
    let value = node
        .pointer(&format!("/inputs/{input}"))
        .and_then(find_f64)?;
    Some(value.add(0.5).floor() as i64)
}

fn is_octaves_fixed(state: &GraphState<'_>, id: &str, node: &Value) -> bool {
    let unlinked = find_link(state, node, "octaves").is_none();
    unlinked && !is_animated(state.manifest, id, "octaves")
}

fn find_turbulence_vertex_octaves(state: &GraphState<'_>, id: &str, node: &Value) -> Option<usize> {
    let octaves = find_static_octaves(state, id, node, "octaves")
        .unwrap_or(NOISE_DEFAULT_OCTAVES)
        .clamp(1, MAX_OCTAVES);
    let vertex = find_static_octaves(state, id, node, "vertexOctaves")?.clamp(0, MAX_OCTAVES);
    let count = vertex.min(octaves) as usize;
    let octaves_fixed = is_octaves_fixed(state, id, node);
    let fits = state.vtx_count + count <= VERTEX_COMPONENTS.len();
    (octaves_fixed && count > 0 && fits).then_some(count)
}

fn is_vertex_covering_fragment(state: &GraphState<'_>, id: &str, node: &Value) -> bool {
    let octaves = find_static_octaves(state, id, node, "octaves")
        .unwrap_or(NOISE_DEFAULT_OCTAVES)
        .clamp(1, MAX_OCTAVES);
    let vertex = find_static_octaves(state, id, node, "vertexOctaves")
        .map(|value| value.clamp(0, MAX_OCTAVES));
    is_octaves_fixed(state, id, node) && vertex.is_some_and(|count| count >= octaves)
}

fn format_noise_args(index: usize, position: &str, turbulence: bool) -> String {
    format!(
        "{position}, {}, {}, {}, {}, {}, {}, {turbulence}",
        format_param(index, "seed"),
        format_param(index, "phase"),
        format_param(index, "loopCells"),
        format_param(index, "octaves"),
        format_param(index, "omega"),
        format_param(index, "lacunarity"),
    )
}

fn emit_hoisted_turbulence(
    state: &mut GraphState<'_>,
    id: &str,
    index: usize,
    node: &Value,
    pos_v: &str,
    pos_f: &str,
    count: usize,
) {
    let first = state.vtx_count;
    state.vtx_count += count;
    state.vertex_octaves = true;
    let mut terms = Vec::new();
    for octave in 0..count {
        let comp = VERTEX_COMPONENTS[first + octave];
        state.vtx.push(format!(
            "        material.skVtx.{comp} = skm_noise_octave({pos_v}, {}, {}, {}, {}, {octave});",
            format_param(index, "seed"),
            format_param(index, "phase"),
            format_param(index, "loopCells"),
            format_param(index, "lacunarity"),
        ));
        terms.push(format!(
            "sk_turbulence_term(sk_octave_amp({}, {octave}), variable_skVtx.{comp})",
            format_param(index, "omega"),
        ));
    }
    let static_octaves = find_static_octaves(state, id, node, "octaves")
        .unwrap_or(NOISE_DEFAULT_OCTAVES)
        .clamp(1, MAX_OCTAVES) as usize;
    let rest = if count < static_octaves {
        format!(
            " + sk_fbm_acc({}, {count}, 16)",
            format_noise_args(index, pos_f, true)
        )
    } else {
        String::new()
    };
    state.code.push(format!(
        "        float a{index} = {}{rest};",
        terms.join(" + ")
    ));
}

fn emit_vertex_noise(
    state: &mut GraphState<'_>,
    id: &str,
    index: usize,
    node: &Value,
    pos_v: &str,
    pos_f: &str,
    turbulence: bool,
) {
    let comp = VERTEX_COMPONENTS[state.vtx_count];
    state.vtx_count += 1;
    state.vtx.push(format!(
        "        material.skVtx.{comp} = sk_fbm_acc({}, 0, sk_vertex_octaves({}, {}));",
        format_noise_args(index, pos_v, turbulence),
        format_param(index, "vertexOctaves"),
        format_param(index, "octaves"),
    ));
    if is_vertex_covering_fragment(state, id, node) {
        state
            .code
            .push(format!("        float a{index} = variable_skVtx.{comp};"));
    } else {
        state.code.push(format!(
            "        int nv{index} = sk_vertex_octaves({}, {});\n        float a{index} = variable_skVtx.{comp} + sk_fbm_acc({}, nv{index}, 16);",
            format_param(index, "vertexOctaves"),
            format_param(index, "octaves"),
            format_noise_args(index, pos_f, turbulence),
        ));
    }
}

pub(crate) fn emit_noise_node(state: &mut GraphState<'_>, id: &str, index: usize, node: &Value) {
    state.noise = true;
    let turbulence = find_input_str(node, "noiseType").as_deref() == Some("turbulence");
    let pos_f = apply_transform3(state, node, "variable_skPos.xyz");
    let pos_v = apply_transform3(state, node, "getPosition().xyz");
    let hoisted = turbulence
        .then(|| find_turbulence_vertex_octaves(state, id, node))
        .flatten();
    let has_vertex_input = node.pointer("/inputs/vertexOctaves").is_some();
    let has_vertex = has_vertex_input && state.vtx_count < VERTEX_COMPONENTS.len();
    if has_vertex_input && state.vtx_count >= VERTEX_COMPONENTS.len() {
        state.warnings.push(format!(
            "{id}: more than 4 vertex noise nodes; evaluating in the fragment stage"
        ));
    }
    if let Some(count) = hoisted {
        emit_hoisted_turbulence(state, id, index, node, &pos_v, &pos_f, count);
    } else if has_vertex {
        emit_vertex_noise(state, id, index, node, &pos_v, &pos_f, turbulence);
    } else {
        state.code.push(format!(
            "        float a{index} = sk_fbm_acc({}, 0, 16);",
            format_noise_args(index, &pos_f, turbulence),
        ));
    }
    state.code.push(format!(
        "        float v{index} = sk_noise_post(a{index} / sqrt(sk_fbm_ss({}, {})), {}, {}, {}, {}, {turbulence});\n        vec4 n{index} = vec4(vec3(v{index}), 1.0);",
        format_param(index, "octaves"),
        format_param(index, "omega"),
        format_param(index, "gamma"),
        format_param(index, "contrast"),
        format_param(index, "invert"),
        format_param(index, "power"),
    ));
}
