use serde_json::Value;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Usage {
    pub instanced: HashSet<String>,
    pub mesh: HashSet<String>,
    pub flow: HashSet<String>,
}

fn items(v: Option<&Value>) -> Vec<&Value> {
    match v {
        Some(Value::Array(a)) => a.iter().collect(),
        Some(Value::Object(o)) => o.values().collect(),
        _ => Vec::new(),
    }
}

pub fn select_block_materials(block: &Value) -> Vec<String> {
    let procedural = block.pointer("/procedural/material").and_then(Value::as_str);
    let primitives = items(block.get("primitives")).into_iter().filter_map(|p| p.get("material").and_then(Value::as_str));
    procedural.into_iter().chain(primitives).map(String::from).collect()
}

pub fn scan(manifest: &Value) -> Usage {
    let mut usage = Usage::default();
    let mut db_materials: HashMap<String, Vec<String>> = HashMap::new();
    for db in items(manifest.get("datablocks")) {
        let uid = db.get("uid").and_then(Value::as_str).unwrap_or("").to_string();
        let procedural = db.get("procedural").is_some();
        let mats: Vec<String> = items(db.get("primitives"))
            .iter()
            .filter_map(|p| p.get("material").and_then(Value::as_str).map(String::from))
            .collect();
        if !procedural {
            for m in &mats {
                usage.mesh.insert(m.clone());
            }
        }
        db_materials.insert(uid, mats);
    }
    let mut node_db: HashMap<String, String> = HashMap::new();
    for n in items(manifest.get("nodes")) {
        let uid = n.get("uid").and_then(Value::as_str);
        let db = n.get("datablock").and_then(Value::as_str);
        if let (Some(u), Some(d)) = (uid, db) {
            node_db.insert(u.to_string(), d.to_string());
        }
    }
    for g in items(manifest.get("generators")) {
        let pulsed = g.get("kind").and_then(Value::as_str) == Some("lsystem")
            && g.pointer("/pulse/enabled").and_then(Value::as_bool) == Some(true);
        if let (true, Some(m)) = (pulsed, g.pointer("/render/material").and_then(Value::as_str)) {
            usage.flow.insert(m.to_string());
        }
        for module in items(g.get("modules")) {
            let db = module.get("datablock").and_then(Value::as_str).unwrap_or("");
            if let Some(mats) = db_materials.get(db) {
                for m in mats {
                    usage.instanced.insert(m.clone());
                }
            }
        }
        let sources = match g.pointer("/cloner/sources").and_then(Value::as_array) {
            Some(s) => s,
            None => continue,
        };
        for s in sources.iter().filter_map(Value::as_str) {
            let db = node_db.get(s).map(String::as_str).unwrap_or(s);
            if let Some(mats) = db_materials.get(db) {
                for m in mats {
                    usage.instanced.insert(m.clone());
                }
            }
        }
    }
    usage
}
