use crate::usage::model::Usage;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

fn select_items(value: Option<&Value>) -> Vec<&Value> {
    match value {
        Some(Value::Array(items)) => items.iter().collect(),
        Some(Value::Object(map)) => map.values().collect(),
        _ => Vec::new(),
    }
}

fn collect_datablock_materials(
    manifest: &Value,
    mesh: &mut HashSet<String>,
) -> HashMap<String, Vec<String>> {
    let mut datablocks = HashMap::new();
    for datablock in select_items(manifest.get("datablocks")) {
        let uid = datablock
            .get("uid")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let is_procedural = datablock.get("procedural").is_some();
        let materials: Vec<String> = select_items(datablock.get("primitives"))
            .iter()
            .filter_map(|primitive| primitive.get("material").and_then(Value::as_str))
            .map(String::from)
            .collect();
        if !is_procedural {
            mesh.extend(materials.iter().cloned());
        }
        datablocks.insert(uid, materials);
    }
    datablocks
}

fn collect_node_datablocks(manifest: &Value) -> HashMap<String, String> {
    select_items(manifest.get("nodes"))
        .into_iter()
        .filter_map(|node| {
            let uid = node.get("uid").and_then(Value::as_str)?;
            let datablock = node.get("datablock").and_then(Value::as_str)?;
            Some((uid.to_string(), datablock.to_string()))
        })
        .collect()
}

fn insert_datablock_materials(
    datablocks: &HashMap<String, Vec<String>>,
    datablock: &str,
    instanced: &mut HashSet<String>,
) {
    let Some(materials) = datablocks.get(datablock) else {
        return;
    };
    instanced.extend(materials.iter().cloned());
}

fn collect_generator_usage(
    generator: &Value,
    datablocks: &HashMap<String, Vec<String>>,
    node_datablocks: &HashMap<String, String>,
    usage: &mut Usage,
) {
    let is_lsystem = generator.get("kind").and_then(Value::as_str) == Some("lsystem");
    let has_pulse = generator.pointer("/pulse/enabled").and_then(Value::as_bool) == Some(true);
    let is_pulsed_lsystem = is_lsystem && has_pulse;
    let flow_material = generator
        .pointer("/render/material")
        .and_then(Value::as_str);
    if is_pulsed_lsystem && let Some(material) = flow_material {
        usage.flow.insert(material.to_string());
    }
    for module in select_items(generator.get("modules")) {
        let datablock = module
            .get("datablock")
            .and_then(Value::as_str)
            .unwrap_or("");
        insert_datablock_materials(datablocks, datablock, &mut usage.instanced);
    }
    let Some(sources) = generator
        .pointer("/cloner/sources")
        .and_then(Value::as_array)
    else {
        return;
    };
    for source in sources.iter().filter_map(Value::as_str) {
        let datablock = node_datablocks.get(source).map_or(source, String::as_str);
        insert_datablock_materials(datablocks, datablock, &mut usage.instanced);
    }
}

pub(crate) fn select_block_materials(block: &Value) -> Vec<String> {
    let procedural = block
        .pointer("/procedural/material")
        .and_then(Value::as_str);
    let primitives = select_items(block.get("primitives"))
        .into_iter()
        .filter_map(|primitive| primitive.get("material").and_then(Value::as_str));
    procedural
        .into_iter()
        .chain(primitives)
        .map(String::from)
        .collect()
}

pub(crate) fn scan_usage(manifest: &Value) -> Usage {
    let mut usage = Usage {
        instanced: HashSet::new(),
        mesh: HashSet::new(),
        flow: HashSet::new(),
    };
    let datablocks = collect_datablock_materials(manifest, &mut usage.mesh);
    let node_datablocks = collect_node_datablocks(manifest);
    for generator in select_items(manifest.get("generators")) {
        collect_generator_usage(generator, &datablocks, &node_datablocks, &mut usage);
    }
    usage
}
