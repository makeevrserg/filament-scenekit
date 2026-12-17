use godot::classes::Node;
use godot::obj::{Gd, InstanceId};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AuditSceneContext {
    pub(crate) has_scene: bool,
    pub(crate) has_ibl: bool,
    pub(crate) meshes: Vec<Gd<Node>>,
    pub(crate) cloners: Vec<Gd<Node>>,
    pub(crate) lights: Vec<Gd<Node>>,
    pub(crate) lsystems: Vec<Gd<Node>>,
    pub(crate) cloner_source_meshes: HashSet<InstanceId>,
    pub(crate) lsystem_module_datablocks: HashSet<String>,
    pub(crate) animated_nodes: HashSet<InstanceId>,
    pub(crate) animated_props: HashMap<InstanceId, Vec<String>>,
}
