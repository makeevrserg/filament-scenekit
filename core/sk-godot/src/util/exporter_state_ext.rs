use crate::model::ExporterState;
use crate::util::VariantExt;
use godot::obj::InstanceId;

impl ExporterState {
    pub(crate) fn read_kind(&self, instance_id: InstanceId) -> String {
        self.records
            .get(&instance_id)
            .map(|record| record.kind.clone())
            .unwrap_or_default()
    }

    pub(crate) fn read_uid(&self, instance_id: InstanceId) -> String {
        self.records
            .get(&instance_id)
            .map(|record| record.uid.clone())
            .unwrap_or_default()
    }

    pub(crate) fn read_id(&self, instance_id: InstanceId) -> String {
        self.records
            .get(&instance_id)
            .and_then(|record| record.id.clone())
            .unwrap_or_default()
    }

    pub(crate) fn has_uid(&self, instance_id: InstanceId) -> bool {
        self.records.contains_key(&instance_id)
    }

    pub(crate) fn has_id(&self, instance_id: InstanceId) -> bool {
        self.records
            .get(&instance_id)
            .is_some_and(|record| record.id.is_some())
    }

    pub(crate) fn build_pointer(&self, instance_id: InstanceId) -> String {
        let Some(record) = self.records.get(&instance_id) else {
            return String::new();
        };
        let id = record.id.clone().unwrap_or_default();
        match record.kind.as_str() {
            "effector" => format!("/effectors/{id}"),
            "field" => format!("/fields/{id}"),
            "cloner" | "lsystem" => format!("/generators/{id}"),
            "light" => format!("/lights/{id}"),
            "camera" => format!("/cameras/{id}"),
            "deformer" => format!("/deformers/{id}"),
            _ => format!("/node/{}", record.uid),
        }
    }

    pub(crate) fn find_material_id(&self, instance_id: InstanceId) -> Option<String> {
        self.material_ids.get(&instance_id).cloned()
    }

    pub(crate) fn pick_free_material_id(&self) -> String {
        let mut number = self.material_ids.len() + 1;
        let mut id = format!("material_{number}");
        while self.material_ids.values().any(|existing| *existing == id) {
            number += 1;
            id = format!("material_{number}");
        }
        id
    }

    pub(crate) fn has_material_manifest(&self, id: &str) -> bool {
        self.materials.iter_shared().any(|manifest| {
            manifest
                .get("id")
                .is_some_and(|value| value.compare_text(id).unwrap_or(false))
        })
    }
}
