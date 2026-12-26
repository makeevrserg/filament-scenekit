use godot::builtin::{PackedStringArray, VarDictionary};
use godot::classes::{
    Camera3D, Environment, Light3D, Material, Mesh, MeshInstance3D, MultiMesh,
    MultiMeshInstance3D, Node3D, ShaderMaterial,
};
use godot::obj::Gd;
use sk_godot_simulation::object::SkCore;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone)]
pub(crate) struct PreviewState {
    pub(crate) core: Option<Gd<SkCore>>,
    pub(crate) is_ready: bool,
    pub(crate) is_drawn: bool,
    pub(crate) has_visuals: bool,
    pub(crate) free_camera: bool,
    pub(crate) last_events: PackedStringArray,
    pub(crate) tick_duration: Duration,
    pub(crate) apply_duration: Duration,
    pub(crate) instances: i64,
    pub(crate) root: Option<Gd<Node3D>>,
    pub(crate) manifest: VarDictionary,
    pub(crate) built: VarDictionary,
    pub(crate) camera: Option<Gd<Camera3D>>,
    pub(crate) camera_id: String,
    pub(crate) camera_index: Option<usize>,
    pub(crate) environment: Option<Gd<Environment>>,
    pub(crate) mesh_nodes: Vec<MeshNode>,
    pub(crate) lights: Vec<LightNode>,
    pub(crate) lights_by_id: HashMap<String, Gd<Light3D>>,
    pub(crate) modules: Vec<PreviewModule>,
    pub(crate) meshes: HashMap<String, Option<Gd<Mesh>>>,
    pub(crate) materials: HashMap<String, PreviewMaterial>,
    pub(crate) watch: Vec<WatchEntry>,
    pub(crate) datablocks: HashMap<String, VarDictionary>,
    pub(crate) material_defs: HashMap<String, VarDictionary>,
    pub(crate) clip_duration: Duration,
    pub(crate) is_scrubbing: bool,
}

impl PreviewState {
    pub(crate) fn new() -> Self {
        Self {
            core: None,
            is_ready: false,
            is_drawn: true,
            has_visuals: false,
            free_camera: false,
            last_events: PackedStringArray::new(),
            tick_duration: Duration::ZERO,
            apply_duration: Duration::ZERO,
            instances: 0,
            root: None,
            manifest: VarDictionary::new(),
            built: VarDictionary::new(),
            camera: None,
            camera_id: String::new(),
            camera_index: None,
            environment: None,
            mesh_nodes: Vec::new(),
            lights: Vec::new(),
            lights_by_id: HashMap::new(),
            modules: Vec::new(),
            meshes: HashMap::new(),
            materials: HashMap::new(),
            watch: Vec::new(),
            datablocks: HashMap::new(),
            material_defs: HashMap::new(),
            clip_duration: Duration::ZERO,
            is_scrubbing: false,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct MeshNode {
    pub(crate) index: usize,
    pub(crate) mesh: Gd<MeshInstance3D>,
}

#[derive(Debug, Clone)]
pub(crate) struct LightNode {
    pub(crate) index: usize,
    pub(crate) light: Gd<Light3D>,
}

#[derive(Debug, Clone)]
pub(crate) struct PreviewModule {
    pub(crate) holder: Gd<MultiMeshInstance3D>,
    pub(crate) multimesh: Gd<MultiMesh>,
    pub(crate) index: usize,
    pub(crate) generator: String,
    pub(crate) symbol: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PreviewMaterial {
    pub(crate) material: Option<Gd<Material>>,
}

#[derive(Debug, Clone)]
pub(crate) struct WatchEntry {
    pub(crate) pointer: String,
    pub(crate) watch: PreviewWatch,
}

#[derive(Debug, Clone)]
pub(crate) struct PreviewWatch {
    pub(crate) material: Gd<ShaderMaterial>,
    pub(crate) uniforms: VarDictionary,
    pub(crate) property: String,
}
