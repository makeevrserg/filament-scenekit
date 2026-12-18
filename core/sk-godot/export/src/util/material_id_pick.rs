use godot::obj::InstanceId;
use std::collections::HashMap;

pub(crate) fn pick_free_material_id(material_ids: &HashMap<InstanceId, String>) -> String {
    let mut number = material_ids.len() + 1;
    let mut id = format!("material_{number}");
    while material_ids.values().any(|existing| *existing == id) {
        number += 1;
        id = format!("material_{number}");
    }
    id
}
