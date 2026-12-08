use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};

use sk_core::{Scene, Value, procedural};

uniffi::setup_scaffolding!();

#[derive(Debug, uniffi::Error)]
pub enum SkError {
    InvalidJson { reason: String },
    Binding { reason: String },
}

impl fmt::Display for SkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SkError::InvalidJson { reason } => write!(f, "invalid scene json: {reason}"),
            SkError::Binding { reason } => write!(f, "binding: {reason}"),
        }
    }
}

impl std::error::Error for SkError {}

#[derive(uniffi::Record)]
pub struct ModuleInfo {
    pub symbol: String,
    pub datablock: String,
    pub count: u32,
}

#[derive(uniffi::Record)]
pub struct GeneratorInfo {
    pub id: String,
    pub node: String,
    pub modules: Vec<ModuleInfo>,
}

#[derive(uniffi::Record)]
pub struct BindingState {
    pub id: String,
    pub kind: String,
    pub number: f64,
    pub text: String,
}

#[derive(uniffi::Record)]
pub struct LayerState {
    pub layer: String,
    pub state: String,
}

#[derive(uniffi::Record)]
pub struct PropertyValue {
    pub pointer: String,
    pub values: Vec<f64>,
}

#[derive(uniffi::Record)]
pub struct DeformedMesh {
    pub positions: Vec<u8>,
    pub normals: Vec<u8>,
}

#[derive(uniffi::Record)]
pub struct MeshData {
    pub positions: Vec<u8>,
    pub normals: Vec<u8>,
    pub uvs: Vec<u8>,
    pub indices: Vec<u8>,
}

#[derive(uniffi::Record)]
pub struct GeometryGroup {
    pub material: Option<String>,
    pub index_start: u32,
    pub index_count: u32,
}

#[derive(uniffi::Record)]
pub struct GeneratedGeometry {
    pub epoch: u64,
    pub lines: bool,
    pub positions: Vec<u8>,
    pub normals: Vec<u8>,
    pub uvs: Vec<u8>,
    pub indices: Vec<u8>,
    pub groups: Vec<GeometryGroup>,
}

#[derive(uniffi::Record)]
pub struct PulseRows {
    pub rows: Vec<u8>,
    pub count: u32,
    pub capacity: u32,
    pub length: f32,
    pub tail: f32,
    pub spread: f32,
}

#[derive(uniffi::Record)]
pub struct LSystemInfo {
    pub id: String,
    pub node: String,
}

#[derive(uniffi::Object)]
pub struct SkCore {
    scene: Mutex<Scene>,
    parents: Vec<Option<usize>>,
}

impl SkCore {
    fn set(&self, id: &str, value: Value) -> Result<(), SkError> {
        self.scene().set_binding(id, value).map_err(|reason| SkError::Binding { reason })
    }

    fn scene(&self) -> MutexGuard<'_, Scene> {
        self.scene.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[uniffi::export]
impl SkCore {
    #[uniffi::constructor]
    pub fn from_json(json: String) -> Result<Arc<Self>, SkError> {
        let scene = Scene::from_json(&json).map_err(|error| SkError::InvalidJson { reason: error.to_string() })?;
        let mut parents = vec![None; scene.manifest().nodes.len()];
        for (i, node) in scene.manifest().nodes.iter().enumerate() {
            for &child in &node.children {
                if let Some(slot) = parents.get_mut(child) {
                    *slot = Some(i);
                }
            }
        }
        Ok(Arc::new(Self { scene: Mutex::new(scene), parents }))
    }

    pub fn tick(&self, dt_seconds: f32) {
        self.scene().tick(dt_seconds);
    }

    pub fn time(&self) -> f64 {
        self.scene().time()
    }

    pub fn node_count(&self) -> u32 {
        self.parents.len() as u32
    }

    pub fn node_worlds(&self) -> Vec<u8> {
        floats_to_bytes(self.scene().node_worlds().iter().flat_map(|m| m.0))
    }

    pub fn node_visible(&self) -> Vec<u8> {
        let scene = self.scene();
        let nodes = &scene.manifest().nodes;
        (0..nodes.len())
            .map(|start| {
                let mut at = Some(start);
                let mut hops = 0;
                while let Some(i) = at {
                    if !nodes[i].visible || hops > nodes.len() {
                        return 0;
                    }
                    at = self.parents[i];
                    hops += 1;
                }
                1
            })
            .collect()
    }

    pub fn set_number(&self, id: String, value: f64) -> Result<(), SkError> {
        self.set(&id, Value::Number(value))
    }

    pub fn set_bool(&self, id: String, value: bool) -> Result<(), SkError> {
        self.set(&id, Value::Bool(value))
    }

    pub fn set_text(&self, id: String, value: String) -> Result<(), SkError> {
        self.set(&id, Value::Text(value))
    }

    pub fn fire(&self, id: String) -> Result<(), SkError> {
        self.scene().fire(&id).map_err(|reason| SkError::Binding { reason })
    }

    pub fn bindings(&self) -> Vec<BindingState> {
        self.scene()
            .bindings()
            .into_iter()
            .map(|(id, value)| match value {
                Value::Number(n) => BindingState { id, kind: "number".into(), number: n, text: String::new() },
                Value::Bool(b) => BindingState { id, kind: "bool".into(), number: f64::from(u8::from(b)), text: String::new() },
                Value::Text(t) => BindingState { id, kind: "text".into(), number: 0.0, text: t },
                Value::Vector(v) => BindingState { id, kind: "vector".into(), number: v.first().copied().unwrap_or(0.0), text: String::new() },
            })
            .collect()
    }

    pub fn layer_states(&self) -> Vec<LayerState> {
        self.scene().layer_states().into_iter().map(|(layer, state)| LayerState { layer, state }).collect()
    }

    pub fn take_events(&self) -> Vec<String> {
        self.scene().take_events().into_iter().map(|e| e.name).collect()
    }

    pub fn properties(&self) -> Vec<PropertyValue> {
        self.scene()
            .properties()
            .into_iter()
            .filter_map(|(pointer, value)| match value {
                Value::Text(_) => None,
                other => Some(PropertyValue { pointer, values: other.components() }),
            })
            .collect()
    }

    pub fn deformed_nodes(&self) -> Vec<String> {
        self.scene().deformed_nodes()
    }

    pub fn deformer_signature(&self, node_uid: String) -> Vec<f32> {
        self.scene().deformer_signature(&node_uid)
    }

    pub fn deform_mesh(&self, node_uid: String, positions: Vec<u8>, normals: Vec<u8>) -> DeformedMesh {
        let mut points = bytes_to_floats(&positions);
        let mut directions = bytes_to_floats(&normals);
        self.scene().deform_mesh(&node_uid, &mut points, &mut directions);
        DeformedMesh { positions: floats_to_bytes(points), normals: floats_to_bytes(directions) }
    }

    pub fn generators(&self) -> Vec<GeneratorInfo> {
        self.scene()
            .generators()
            .iter()
            .map(|g| GeneratorInfo {
                id: g.id.clone(),
                node: g.node.clone(),
                modules: g
                    .modules
                    .iter()
                    .map(|m| ModuleInfo { symbol: m.symbol.clone(), datablock: m.datablock.clone(), count: m.transforms.len() as u32 })
                    .collect(),
            })
            .collect()
    }

    pub fn module_transforms(&self, generator_id: String, symbol: String) -> Vec<u8> {
        let scene = self.scene();
        scene
            .generators()
            .iter()
            .find(|g| g.id == generator_id)
            .and_then(|g| g.modules.iter().find(|m| m.symbol == symbol))
            .map(|m| floats_to_bytes(m.transforms.iter().flatten().copied()))
            .unwrap_or_default()
    }

    pub fn lsystems(&self) -> Vec<LSystemInfo> {
        let scene = self.scene();
        let manifest = scene.manifest();
        manifest
            .generators
            .iter()
            .filter(|g| g.kind == "lsystem")
            .filter_map(|g| {
                let node = manifest.nodes.iter().find(|n| n.generator.as_deref() == Some(g.id.as_str()))?;
                Some(LSystemInfo { id: g.id.clone(), node: node.uid.clone() })
            })
            .collect()
    }

    pub fn lsystem_epoch(&self, id: String) -> u64 {
        self.scene().lsystem(&id).map_or(0, |s| s.epoch())
    }

    pub fn lsystem_pulses(&self, id: String) -> Option<PulseRows> {
        let scene = self.scene();
        let table = scene.lsystem(&id)?.pulses()?;
        Some(PulseRows {
            rows: floats_to_bytes(table.rows.iter().copied()),
            count: table.count,
            capacity: table.capacity,
            length: table.length,
            tail: table.tail,
            spread: table.spread,
        })
    }

    pub fn lsystem_geometry(&self, id: String) -> Option<GeneratedGeometry> {
        let scene = self.scene();
        let system = scene.lsystem(&id)?;
        let g = system.geometry();
        Some(GeneratedGeometry {
            epoch: system.epoch(),
            lines: g.lines,
            positions: floats_to_bytes(g.positions.iter().copied()),
            normals: floats_to_bytes(g.normals.iter().copied()),
            uvs: floats_to_bytes(g.uvs.iter().copied()),
            indices: g.indices.iter().flat_map(|i| i.to_le_bytes()).collect(),
            groups: g
                .groups
                .iter()
                .map(|gr| GeometryGroup { material: gr.material.clone(), index_start: gr.start, index_count: gr.count })
                .collect(),
        })
    }

    pub fn module_colors(&self, generator_id: String, symbol: String) -> Vec<u8> {
        let scene = self.scene();
        scene
            .generators()
            .iter()
            .find(|g| g.id == generator_id)
            .and_then(|g| g.modules.iter().find(|m| m.symbol == symbol))
            .map(|m| floats_to_bytes(m.colors.iter().flatten().copied()))
            .unwrap_or_default()
    }
}

#[uniffi::export]
pub fn sphere_mesh(radius: f32, longitude_segments: u32, latitude_segments: u32) -> MeshData {
    mesh_data(procedural::sphere(radius, longitude_segments, latitude_segments))
}

#[uniffi::export]
pub fn plane_mesh(width: f32, depth: f32, segments_x: u32, segments_y: u32, orientation: String) -> MeshData {
    mesh_data(procedural::plane([width, depth], [segments_x, segments_y], &orientation))
}

fn mesh_data(mesh: procedural::MeshBuffers) -> MeshData {
    MeshData {
        positions: floats_to_bytes(mesh.positions),
        normals: floats_to_bytes(mesh.normals),
        uvs: floats_to_bytes(mesh.uvs),
        indices: mesh.indices.iter().flat_map(|i| i.to_le_bytes()).collect(),
    }
}

fn floats_to_bytes(values: impl IntoIterator<Item = f32>) -> Vec<u8> {
    values.into_iter().flat_map(f32::to_le_bytes).collect()
}

fn bytes_to_floats(bytes: &[u8]) -> Vec<f32> {
    bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}
