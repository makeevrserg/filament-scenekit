use crate::graph::model::{GraphError, GraphState, PendingLayer, TextureGroup};
use crate::graph::util::{
    collect_stops, emit_noise_node, emit_uv, find_input_str, find_link, format_param,
    resolve_image_size, resolve_var,
};
use serde_json::Value;

fn emit_image_node(state: &mut GraphState<'_>, index: usize, node: &Value) {
    let texture = node
        .pointer("/inputs/texture/texture")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let srgb = find_input_str(node, "colorSpace").as_deref() != Some("linear");
    let size = resolve_image_size(state, texture);
    let existing = state.groups.iter().position(|group| {
        group.srgb == srgb && group.width == size.width && group.height == size.height
    });
    let group_index = match existing {
        Some(position) => position,
        None => {
            let next = state.groups.len();
            state.groups.push(TextureGroup {
                sampler: format!("scenekit_images_{next}"),
                srgb,
                width: size.width,
                height: size.height,
                textures: Vec::new(),
            });
            next
        }
    };
    if !state.groups[group_index].textures.contains(&texture) {
        state.groups[group_index].textures.push(texture);
    }
    let layer_name = format!("n{index}_layer");
    let uniform_pos = state
        .uniforms
        .iter()
        .position(|uniform| uniform.name == layer_name);
    if let Some(uniform_index) = uniform_pos {
        state.pending.push(PendingLayer {
            uniform_index,
            group_index,
            texture,
        });
    }
    let uv = emit_uv(state, index, node);
    state.code.push(format!(
        "        vec4 s{index} = texture(materialParams_scenekit_images_{group_index}, vec3({}, {}));\n        vec4 n{index} = vec4(sk_img(s{index}.rgb, {}, {}), s{index}.a);",
        uv.vec2,
        format_param(index, "layer"),
        format_param(index, "invert"),
        format_param(index, "power"),
    ));
}

fn emit_gradient_generator_node(state: &mut GraphState<'_>, id: &str, index: usize, node: &Value) {
    let raw_type = find_input_str(node, "gradientType");
    let gradient_type = raw_type.as_deref().unwrap_or("linear");
    let mode = find_input_str(node, "repetitionMode").unwrap_or_else(|| "clamp".to_string());
    if mode != "clamp" && mode != "mirror" {
        state
            .warnings
            .push(format!("{id}: repetitionMode {mode} treated as clamp"));
    }
    let uv = emit_uv(state, index, node);
    let value = match gradient_type {
        "radial" => format!("sk_gen_radial({})", uv.vec2),
        "polygonal" => format!(
            "sk_gen_polygon({}, {})",
            uv.vec2,
            format_param(index, "polygonSides")
        ),
        "linear" => uv.x,
        other => {
            state
                .warnings
                .push(format!("{id}: gradientType {other} treated as linear"));
            uv.x
        }
    };
    let mirror = mode == "mirror";
    state.code.push(format!(
        "        float g{index} = sk_gen_post(sk_rep({value}, {}, {mirror}), {}, {});\n        vec4 n{index} = vec4(vec3(g{index}), 1.0);",
        format_param(index, "repetition"),
        format_param(index, "gamma"),
        format_param(index, "invert"),
    ));
}

fn emit_gradient_node(state: &mut GraphState<'_>, index: usize, node: &Value) {
    let stops = collect_stops(node);
    let smooth = find_input_str(node, "interpolation").as_deref() == Some("smooth");
    let texture_var = match find_link(state, node, "texture") {
        Some(target) => format!("sk_luma({}.rgb)", resolve_var(state, &target)),
        None => "0.0".to_string(),
    };
    state
        .code
        .push(format!("        float t{index} = {texture_var};"));
    if stops.is_empty() {
        state
            .code
            .push(format!("        vec3 c{index} = vec3(0.0);"));
    } else {
        state.code.push(format!(
            "        vec3 c{index} = {};",
            format_param(index, "c0")
        ));
        for stop_index in 1..stops.len() {
            state.code.push(format!(
                "        c{index} = sk_step(t{index}, c{index}, {}, {}, {}, {smooth});",
                format_param(index, &format!("p{}", stop_index - 1)),
                format_param(index, &format!("p{stop_index}")),
                format_param(index, &format!("c{stop_index}")),
            ));
        }
    }
    state
        .code
        .push(format!("        vec4 n{index} = vec4(c{index}, 1.0);"));
}

fn resolve_mix_side(state: &GraphState<'_>, node: &Value, index: usize, key: &str) -> String {
    match find_link(state, node, key) {
        Some(target) => resolve_var(state, &target),
        None => format!("vec4({}, 1.0)", format_param(index, key)),
    }
}

fn emit_mix_node(state: &mut GraphState<'_>, id: &str, index: usize, node: &Value) {
    let blend = find_input_str(node, "blend").unwrap_or_else(|| "mix".to_string());
    if blend != "mix" && blend != "multiply" {
        state
            .warnings
            .push(format!("{id}: blend {blend} treated as mix"));
    }
    let bg = resolve_mix_side(state, node, index, "bg");
    let fg = resolve_mix_side(state, node, index, "fg");
    let amount = match find_link(state, node, "mix") {
        Some(target) => format!("sk_luma({}.rgb)", resolve_var(state, &target)),
        None => format_param(index, "mix"),
    };
    let is_multiply = blend == "multiply";
    state.code.push(format!(
        "        vec4 n{index} = sk_mix({bg}, {fg}, {amount}, {is_multiply});"
    ));
}

fn emit_color_correction_node(state: &mut GraphState<'_>, index: usize, node: &Value) {
    let input = match find_link(state, node, "input") {
        Some(target) => resolve_var(state, &target),
        None => "vec4(0.0, 0.0, 0.0, 1.0)".to_string(),
    };
    let args: Vec<String> = [
        "brightness",
        "invert",
        "hue",
        "saturation",
        "gamma",
        "contrast",
        "gain",
        "exposure",
        "mask",
    ]
    .iter()
    .map(|name| format_param(index, name))
    .collect();
    state.code.push(format!(
        "        vec4 n{index} = sk_cc({input}, {});",
        args.join(", ")
    ));
}

fn emit_range_node(state: &mut GraphState<'_>, index: usize, node: &Value) {
    let input = match find_link(state, node, "input") {
        Some(target) => format!("{}.rgb", resolve_var(state, &target)),
        None => format_param(index, "input"),
    };
    let smooth = find_input_str(node, "interpolation").as_deref() == Some("smoothstep");
    state.code.push(format!(
        "        vec4 n{index} = vec4(sk_range({input}, {}, {}, {}, {}, {}, {smooth}), 1.0);",
        format_param(index, "inputMin"),
        format_param(index, "inputMax"),
        format_param(index, "outputMin"),
        format_param(index, "outputMax"),
        format_param(index, "clamp"),
    ));
}

pub(crate) fn emit_node(
    state: &mut GraphState<'_>,
    id: &str,
    index: usize,
    node_type: &str,
    node: &Value,
) -> Result<(), GraphError> {
    match node_type {
        "scenekit_transform" => {}
        "scenekit_color" => {
            state.code.push(format!(
                "        vec4 n{index} = vec4({}, 1.0);",
                format_param(index, "color")
            ));
        }
        "scenekit_image" => emit_image_node(state, index, node),
        "scenekit_gradient_generator" => emit_gradient_generator_node(state, id, index, node),
        "scenekit_gradient" => emit_gradient_node(state, index, node),
        "mix" => emit_mix_node(state, id, index, node),
        "scenekit_color_correction" => emit_color_correction_node(state, index, node),
        "scenekit_range" => emit_range_node(state, index, node),
        "scenekit_noise" => emit_noise_node(state, id, index, node),
        other => {
            return Err(GraphError::UnsupportedNodeType {
                id: id.to_string(),
                node_type: other.to_string(),
            });
        }
    }
    Ok(())
}
