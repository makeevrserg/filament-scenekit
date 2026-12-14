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

fn collect_datablock_materials(
    manifest: &Value,
    generated: &mut HashSet<String>,
    mesh: &mut HashSet<String>,
) -> HashMap<String, Vec<String>> {
    let mut datablocks = HashMap::new();
    for datablock in select_items(manifest.get("datablocks")) {
        let uid = datablock
            .get("uid")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let is_procedural = datablock.get("procedural").is_some_and(Value::is_object);
        let materials = select_block_materials(datablock);
        if is_procedural {
            generated.extend(materials.iter().cloned());
        } else {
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
    if is_lsystem {
        let mut has_inherited_pen = false;
        for pen in select_items(generator.get("pens")) {
            if let Some(material) = pen.get("material").and_then(Value::as_str) {
                usage.generated.insert(material.to_string());
            } else {
                has_inherited_pen = true;
            }
        }
        if let Some(material) = flow_material {
            if is_pulsed_lsystem {
                usage.flow.insert(material.to_string());
                if has_inherited_pen {
                    usage.generated.insert(material.to_string());
                }
            } else {
                usage.generated.insert(material.to_string());
            }
        }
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

pub(crate) fn scan_usage(manifest: &Value) -> Usage {
    let mut usage = Usage {
        generated: HashSet::new(),
        instanced: HashSet::new(),
        mesh: HashSet::new(),
        flow: HashSet::new(),
    };
    let datablocks = collect_datablock_materials(manifest, &mut usage.generated, &mut usage.mesh);
    let node_datablocks = collect_node_datablocks(manifest);
    for generator in select_items(manifest.get("generators")) {
        collect_generator_usage(generator, &datablocks, &node_datablocks, &mut usage);
    }
    usage
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn names(set: &HashSet<String>) -> Vec<&str> {
        let mut out: Vec<&str> = set.iter().map(String::as_str).collect();
        out.sort_unstable();
        out
    }

    #[test]
    fn splits_procedural_and_mesh_materials() {
        let usage = scan_usage(&json!({
            "datablocks": [
                {"uid": "a", "procedural": {"material": "gen"}},
                {"uid": "b", "primitives": [{"material": "mesh"}]}
            ]
        }));
        assert_eq!(names(&usage.generated), ["gen"]);
        assert_eq!(names(&usage.mesh), ["mesh"]);
    }

    #[test]
    fn lsystem_pens_are_generated() {
        let usage = scan_usage(&json!({
            "generators": [{"kind": "lsystem", "pens": [{"material": "pen"}]}]
        }));
        assert_eq!(names(&usage.generated), ["pen"]);
        assert!(usage.flow.is_empty());
    }

    #[test]
    fn pulsed_lsystem_uses_flow_and_inherited_pen_adds_generated() {
        let usage = scan_usage(&json!({
            "generators": [{
                "kind": "lsystem",
                "pulse": {"enabled": true},
                "pens": [{}],
                "render": {"material": "m"}
            }]
        }));
        assert_eq!(names(&usage.flow), ["m"]);
        assert_eq!(names(&usage.generated), ["m"]);
    }

    #[test]
    fn cloner_sources_mark_instanced() {
        let usage = scan_usage(&json!({
            "datablocks": [{"uid": "d", "primitives": [{"material": "x"}]}],
            "nodes": [{"uid": "n", "datablock": "d"}],
            "generators": [{"cloner": {"sources": ["n"]}}]
        }));
        assert_eq!(names(&usage.instanced), ["x"]);
    }
}
