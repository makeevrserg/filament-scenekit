use crate::model::{ExportedNode, SceneContent};
use godot::builtin::{Array, PackedStringArray, VarDictionary, Variant};
use godot::classes::{Node3D, Texture2D};
use godot::meta::ToGodot;
use godot::obj::{Gd, InstanceId};
use sk_godot_scriptvalue::util::VariantExt;
use std::collections::{HashMap, HashSet};

#[derive(Debug)]
pub(crate) struct ExporterState {
    pub(crate) warnings: Variant,
    pub(crate) root: Option<Gd<Node3D>>,
    pub(crate) content: Option<SceneContent>,
    pub(crate) nodes: Array<VarDictionary>,
    pub(crate) exported: Vec<Gd<Node3D>>,
    pub(crate) records: HashMap<InstanceId, ExportedNode>,
    pub(crate) used_uids: HashSet<String>,
    pub(crate) counters: HashMap<String, i64>,
    pub(crate) generators: Array<VarDictionary>,
    pub(crate) effectors: Array<VarDictionary>,
    pub(crate) fields: Array<VarDictionary>,
    pub(crate) lights: Array<VarDictionary>,
    pub(crate) cameras: Array<VarDictionary>,
    pub(crate) deformers: Array<VarDictionary>,
    pub(crate) datablocks: Array<VarDictionary>,
    pub(crate) materials: Array<VarDictionary>,
    pub(crate) material_ids: HashMap<InstanceId, String>,
    pub(crate) images: Vec<Gd<Texture2D>>,
    pub(crate) image_index: HashMap<InstanceId, i64>,
    pub(crate) meshes: VarDictionary,
    pub(crate) files: VarDictionary,
    pub(crate) copies: VarDictionary,
    pub(crate) clip_ids: VarDictionary,
    pub(crate) durations: VarDictionary,
}

impl ExporterState {
    pub(crate) fn new() -> Self {
        Self {
            warnings: PackedStringArray::new().to_variant(),
            root: None,
            content: None,
            nodes: Array::new(),
            exported: Vec::new(),
            records: HashMap::new(),
            used_uids: HashSet::new(),
            counters: HashMap::new(),
            generators: Array::new(),
            effectors: Array::new(),
            fields: Array::new(),
            lights: Array::new(),
            cameras: Array::new(),
            deformers: Array::new(),
            datablocks: Array::new(),
            materials: Array::new(),
            material_ids: HashMap::new(),
            images: Vec::new(),
            image_index: HashMap::new(),
            meshes: VarDictionary::new(),
            files: VarDictionary::new(),
            copies: VarDictionary::new(),
            clip_ids: VarDictionary::new(),
            durations: VarDictionary::new(),
        }
    }

    pub(crate) fn find_record(&self, instance_id: InstanceId) -> Option<&ExportedNode> {
        self.records.get(&instance_id)
    }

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

    pub(crate) fn find_material_id(&self, instance_id: InstanceId) -> Option<String> {
        self.material_ids.get(&instance_id).cloned()
    }

    pub(crate) fn has_material_manifest(&self, id: &str) -> bool {
        self.materials.iter_shared().any(|manifest| {
            manifest
                .get("id")
                .is_some_and(|value| value.compare_text(id).unwrap_or(false))
        })
    }
}
