use crate::model::{MaterialAnalysis, OversizedTexture};
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VarDictionaryExt, VariantExt, format_script_text};
use godot::builtin::{Variant, varray};
use godot::classes::{Object, Texture2D};
use godot::obj::Gd;
use std::collections::{HashMap, HashSet};
use std::ops::{Add, Sub};

const DEFAULT_NOISE_OCTAVES: f64 = 5.0;
const MAX_VERTEX_NOISE_SLOTS: i64 = 4;
const MAX_TEXTURE_DIM: i64 = 1024;
const MATERIAL_SLOT_LINKS: [&str; 4] = [
    "link_baseColor",
    "link_emissive",
    "link_opacity",
    "link_bump",
];

fn index_material_nodes(
    material: &Gd<Object>,
) -> Result<HashMap<String, Gd<Object>>, ScriptValueError> {
    let mut by_id = HashMap::new();
    let nodes = material.read_property("nodes").to_script_array()?;
    for entry in nodes.iter_shared() {
        let Some(node) = entry.to_object() else {
            continue;
        };
        let id = node.read_property("id").to_script_string()?;
        if !id.is_empty() {
            by_id.insert(id, node);
        }
    }
    Ok(by_id)
}

fn collect_reachable_nodes(material: &Gd<Object>) -> Result<Vec<Gd<Object>>, ScriptValueError> {
    let by_id = index_material_nodes(material)?;
    let mut queue = Vec::new();
    for slot in MATERIAL_SLOT_LINKS {
        let slot_id = material.read_property(slot).to_script_string()?;
        if !slot_id.is_empty() {
            queue.push(slot_id);
        }
    }
    let mut visited = HashSet::new();
    let mut reachable = Vec::new();
    while let Some(current_id) = queue.pop() {
        if visited.contains(&current_id) {
            continue;
        }
        let Some(node) = by_id.get(&current_id) else {
            continue;
        };
        visited.insert(current_id);
        reachable.push(node.clone());
        let links = node.read_property("links").to_script_dictionary()?;
        for (_port, linked) in links.iter_shared() {
            let target_id = linked.to_script_string()?;
            if !target_id.is_empty() && !visited.contains(&target_id) {
                queue.push(target_id);
            }
        }
    }
    Ok(reachable)
}

fn record_noise_node(
    node: &Gd<Object>,
    analysis: &mut MaterialAnalysis,
    vertex_slots_used: &mut i64,
) -> Result<(), ScriptValueError> {
    let values = node
        .call_script_method("param_values", &[])?
        .to_script_dictionary()?;
    let octaves_value = values
        .resolve_entry("octaves", DEFAULT_NOISE_OCTAVES)
        .to_script_float()?;
    let octaves = octaves_value.add(0.5).floor().clamp(1.0, 16.0) as i64;
    let vertex_value = values
        .resolve_entry("vertexOctaves", 0.0)
        .to_script_float()?;
    let vertex_octaves = vertex_value.add(0.5).floor().clamp(0.0, octaves as f64) as i64;
    let mut effective_vertex_octaves = 0;
    if vertex_octaves > 0 {
        analysis.has_vertex_noise = true;
        let noise_type = values
            .resolve_entry("noiseType", "perlin")
            .to_script_string()?;
        let is_turbulence = noise_type == "turbulence";
        analysis.requested_vtx_slots += if is_turbulence { vertex_octaves } else { 1 };
        let fits_turbulence = *vertex_slots_used + vertex_octaves <= MAX_VERTEX_NOISE_SLOTS;
        if is_turbulence && fits_turbulence {
            *vertex_slots_used += vertex_octaves;
            effective_vertex_octaves = vertex_octaves;
        } else if *vertex_slots_used < MAX_VERTEX_NOISE_SLOTS {
            *vertex_slots_used += 1;
            effective_vertex_octaves = vertex_octaves;
        }
    }
    let remaining = octaves.sub(effective_vertex_octaves).max(0);
    analysis.frag_octaves += remaining;
    if remaining > 0 {
        let id = node.read_property("id");
        let name = format_script_text("%s(%d)", &varray![&id, remaining])?;
        analysis.noise_names.push(name.to_string());
    }
    Ok(())
}

fn record_image_node(
    node: &Gd<Object>,
    analysis: &mut MaterialAnalysis,
) -> Result<(), ScriptValueError> {
    let values = node
        .call_script_method("param_values", &[])?
        .to_script_dictionary()?;
    let texture = values.resolve_entry("texture", Variant::nil());
    let Ok(texture) = texture.try_to::<Gd<Texture2D>>() else {
        return Ok(());
    };
    let width = i64::from(texture.get_width());
    let height = i64::from(texture.get_height());
    analysis.textures.push(texture);
    if width > MAX_TEXTURE_DIM || height > MAX_TEXTURE_DIM {
        analysis.oversized_textures.push(OversizedTexture {
            id: node.read_property("id"),
            width,
            height,
        });
    }
    Ok(())
}

pub(crate) fn analyze_material_graph(
    material: &Gd<Object>,
) -> Result<MaterialAnalysis, ScriptValueError> {
    let mut analysis = MaterialAnalysis {
        frag_octaves: 0,
        requested_vtx_slots: 0,
        noise_names: Vec::new(),
        has_vertex_noise: false,
        oversized_textures: Vec::new(),
        textures: Vec::new(),
    };
    let mut vertex_slots_used = 0;
    for node in collect_reachable_nodes(material)? {
        let node_type = node.read_property("type");
        if node_type.compare_text("scenekit_noise")? {
            record_noise_node(&node, &mut analysis, &mut vertex_slots_used)?;
        } else if node_type.compare_text("scenekit_image")? {
            record_image_node(&node, &mut analysis)?;
        }
    }
    Ok(analysis)
}
