use crate::graph::model::{Compiled, GraphError, GraphState, Ty, Uniform};
use crate::graph::util::{
    build_surface_uniforms, collect_stops, emit_node, find_link, read_value, resolve_var,
    select_node_table,
};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::path::Path;

fn register_gradient_uniforms(state: &mut GraphState<'_>, id: &str, index: usize, node: &Value) {
    for (stop_index, stop) in collect_stops(node).into_iter().enumerate() {
        state.uniforms.push(Uniform {
            name: format!("n{index}_p{stop_index}"),
            ty: Ty::F,
            high: false,
            path: format!("nodes/{id}/inputs/gradient/stops/{stop_index}/position"),
            node: Some(id.to_string()),
            input: Some("gradient".to_string()),
            kind: "number",
            default: vec![stop.position],
            assumed: false,
            extra: None,
        });
        state.uniforms.push(Uniform {
            name: format!("n{index}_c{stop_index}"),
            ty: Ty::F3,
            high: false,
            path: format!("nodes/{id}/inputs/gradient/stops/{stop_index}/color"),
            node: Some(id.to_string()),
            input: Some("gradient".to_string()),
            kind: "color",
            default: stop.color,
            assumed: false,
            extra: None,
        });
    }
}

fn register_node_uniforms(
    state: &mut GraphState<'_>,
    id: &str,
    index: usize,
    node_type: &str,
    node: &Value,
) {
    if node_type == "scenekit_gradient" {
        register_gradient_uniforms(state, id, index, node);
        return;
    }
    for spec in select_node_table(node_type) {
        if find_link(state, node, spec.name).is_some() {
            continue;
        }
        let given = node.get("inputs").and_then(|inputs| inputs.get(spec.name));
        if spec.name == "vertexOctaves" && given.is_none() {
            continue;
        }
        let read = read_value(given, spec.ty, spec.assumed);
        let is_image_layer = node_type == "scenekit_image" && spec.name == "layer";
        let path = if is_image_layer {
            format!("nodes/{id}/inputs/texture")
        } else {
            format!("nodes/{id}/inputs/{}", spec.name)
        };
        let kind = if is_image_layer {
            "layer"
        } else if spec.ty == Ty::F {
            "number"
        } else {
            "vec3"
        };
        state.uniforms.push(Uniform {
            name: format!("n{index}_{}", spec.name),
            ty: spec.ty,
            high: node_type == "scenekit_noise",
            path,
            node: Some(id.to_string()),
            input: Some(spec.name.to_string()),
            kind,
            default: read.values,
            assumed: read.assumed && kind != "layer",
            extra: None,
        });
    }
}

fn select_dependency_links(node_type: &str) -> &'static [&'static str] {
    match node_type {
        "scenekit_image" | "scenekit_gradient_generator" | "scenekit_noise" => &["transform"],
        "scenekit_gradient" => &["texture"],
        "mix" => &["bg", "fg", "mix"],
        "scenekit_color_correction" | "scenekit_range" => &["input"],
        _ => &[],
    }
}

fn visit_node(state: &mut GraphState<'_>, id: &str) -> Result<(), GraphError> {
    if state.seen.contains(id) {
        return Ok(());
    }
    state.seen.insert(id.to_string());
    let node = state
        .nodes
        .get(id)
        .ok_or_else(|| GraphError::MissingNode { id: id.to_string() })?
        .clone();
    let node_type = node.get("type").and_then(Value::as_str).unwrap_or("");
    for link_key in select_dependency_links(node_type) {
        if let Some(target) = find_link(state, &node, link_key) {
            visit_node(state, &target)?;
        }
    }
    let index = state.order.len();
    state.order.push(id.to_string());
    state.indices.insert(id.to_string(), index);
    register_node_uniforms(state, id, index, node_type, &node);
    emit_node(state, id, index, node_type, &node)
}

fn resolve_pending_layers(state: &mut GraphState<'_>) {
    for group in &mut state.groups {
        group.textures.sort_unstable();
    }
    let pending = state.pending.clone();
    for entry in pending {
        let group = &state.groups[entry.group_index];
        let layer = group
            .textures
            .iter()
            .position(|texture| *texture == entry.texture)
            .unwrap_or(0);
        let sampler = group.sampler.clone();
        let uniform = &mut state.uniforms[entry.uniform_index];
        uniform.default = vec![layer as f64];
        uniform.extra = Some(json!({
            "texture": entry.texture,
            "group": entry.group_index,
            "sampler": sampler,
        }));
    }
}

pub(crate) fn compile_graph(
    material: &Value,
    manifest: &Value,
    root: Option<&Path>,
    warnings: &mut Vec<String>,
) -> Result<Compiled, GraphError> {
    let empty = Map::new();
    let nodes = material
        .get("nodes")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let mut state = GraphState {
        nodes,
        manifest,
        root,
        order: Vec::new(),
        indices: HashMap::new(),
        seen: HashSet::new(),
        uniforms: Vec::new(),
        code: Vec::new(),
        vtx: Vec::new(),
        vtx_count: 0,
        groups: Vec::new(),
        pending: Vec::new(),
        uv0: false,
        noise: false,
        vertex_octaves: false,
        warnings,
    };
    let mut slots = HashMap::new();
    for slot in ["baseColor", "emissive", "bump", "opacity"] {
        let target = material
            .pointer(&format!("/links/{slot}"))
            .and_then(Value::as_str);
        let Some(target_id) = target else {
            continue;
        };
        if nodes.contains_key(target_id) {
            visit_node(&mut state, target_id)?;
            slots.insert(slot, resolve_var(&state, target_id));
        } else {
            state
                .warnings
                .push(format!("slot {slot} links to missing node {target_id}"));
        }
    }
    resolve_pending_layers(&mut state);
    Ok(Compiled {
        surface: build_surface_uniforms(material),
        nodes: state.uniforms,
        groups: state.groups,
        frag: state.code.join("\n"),
        vtx: state.vtx,
        uv0: state.uv0,
        noise: state.noise,
        vertex_octaves: state.vertex_octaves,
        order: state.order,
        slots,
    })
}
