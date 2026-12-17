use godot::builtin::{Array, VarDictionary, Variant};
use godot::classes::{Node3D, Script, Texture2D};
use godot::obj::{Gd, InstanceId};
use std::collections::{HashMap, HashSet};

#[derive(Debug)]
pub(crate) struct ExporterState {
    pub(crate) warnings: Variant,
    pub(crate) root: Option<Gd<Node3D>>,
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
    pub(crate) util_script: Option<Gd<Script>>,
    pub(crate) meshes: VarDictionary,
    pub(crate) files: VarDictionary,
    pub(crate) copies: VarDictionary,
    pub(crate) clip_ids: VarDictionary,
    pub(crate) durations: VarDictionary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExportedNode {
    pub(crate) kind: String,
    pub(crate) uid: String,
    pub(crate) index: usize,
    pub(crate) id: Option<String>,
}
