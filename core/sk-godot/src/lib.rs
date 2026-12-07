use godot::prelude::*;
use sk_core::{ModuleOutput, Scene, Value, procedural};

struct SceneKitExtension;

#[gdextension]
unsafe impl ExtensionLibrary for SceneKitExtension {}

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted, rename = SKCore)]
struct SkCore {
    scene: Option<Scene>,
    json: String,
}

fn put(dict: &mut VarDictionary, key: &str, value: impl ToGodot) {
    dict.set(&GString::from(key).to_variant(), &value.to_variant());
}

fn value_variant(value: &Value) -> Variant {
    match value {
        Value::Number(n) => n.to_variant(),
        Value::Bool(b) => b.to_variant(),
        Value::Text(s) => GString::from(s.as_str()).to_variant(),
        Value::Vector(v) => PackedFloat32Array::from(v.iter().map(|x| *x as f32).collect::<Vec<f32>>()).to_variant(),
    }
}

fn variant_value(value: &Variant) -> Option<Value> {
    let kind = value.get_type();
    if kind == VariantType::BOOL {
        Some(Value::Bool(value.to::<bool>()))
    } else if kind == VariantType::INT {
        Some(Value::Number(value.to::<i64>() as f64))
    } else if kind == VariantType::FLOAT {
        Some(Value::Number(value.to::<f64>()))
    } else if kind == VariantType::STRING || kind == VariantType::STRING_NAME {
        Some(Value::Text(value.stringify().to_string()))
    } else {
        None
    }
}

fn mesh_dict(mesh: procedural::MeshBuffers) -> VarDictionary {
    let vec3 = |flat: &[f32]| -> Vec<Vector3> { flat.chunks_exact(3).map(|c| Vector3::new(c[0], c[1], c[2])).collect() };
    let vec2 = |flat: &[f32]| -> Vec<Vector2> { flat.chunks_exact(2).map(|c| Vector2::new(c[0], c[1])).collect() };
    let indices: Vec<i32> = mesh.indices.chunks_exact(3).flat_map(|t| [t[0] as i32, t[2] as i32, t[1] as i32]).collect();
    let mut out = VarDictionary::new();
    put(&mut out, "positions", PackedVector3Array::from(vec3(&mesh.positions)));
    put(&mut out, "normals", PackedVector3Array::from(vec3(&mesh.normals)));
    put(&mut out, "uvs", PackedVector2Array::from(vec2(&mesh.uvs)));
    put(&mut out, "indices", PackedInt32Array::from(indices));
    out
}

impl SkCore {
    fn module(&self, generator_id: &GString, symbol: &GString) -> Option<&ModuleOutput> {
        let (generator_id, symbol) = (generator_id.to_string(), symbol.to_string());
        self.scene
            .as_ref()?
            .generators()
            .iter()
            .find(|g| g.id == generator_id)?
            .modules
            .iter()
            .find(|m| m.symbol == symbol)
    }
}

#[godot_api]
impl SkCore {
    #[func]
    fn load_json(&mut self, json: GString) -> bool {
        match Scene::from_json(&json.to_string()) {
            Ok(scene) => {
                self.scene = Some(scene);
                self.json = json.to_string();
                true
            }
            Err(error) => {
                godot_error!("SKCore.load_json: {error}");
                self.scene = None;
                self.json.clear();
                false
            }
        }
    }

    #[func]
    fn is_loaded(&self) -> bool {
        self.scene.is_some()
    }

    #[func]
    fn reset(&mut self) -> bool {
        if self.json.is_empty() {
            return false;
        }
        match Scene::from_json(&self.json) {
            Ok(scene) => {
                self.scene = Some(scene);
                true
            }
            Err(error) => {
                godot_error!("SKCore.reset: {error}");
                false
            }
        }
    }

    #[func]
    fn tick(&mut self, dt: f64) {
        if let Some(scene) = self.scene.as_mut() {
            scene.tick(dt as f32);
        }
    }

    #[func]
    fn advance(&mut self, seconds: f64, step: f64) {
        let Some(scene) = self.scene.as_mut() else { return };
        let step = step.max(1e-4);
        let mut left = seconds.max(0.0);
        let mut guard = 0;
        while left > 1e-9 && guard < 20_000 {
            let dt = step.min(left);
            scene.tick(dt as f32);
            left -= dt;
            guard += 1;
        }
    }

    #[func]
    fn time(&self) -> f64 {
        self.scene.as_ref().map_or(0.0, Scene::time)
    }

    #[func]
    fn node_count(&self) -> i64 {
        self.scene.as_ref().map_or(0, |s| s.manifest().nodes.len() as i64)
    }

    #[func]
    fn node_worlds(&self) -> PackedFloat32Array {
        let flat: Vec<f32> = self.scene.as_ref().map(|s| s.node_worlds().iter().flat_map(|m| m.0).collect()).unwrap_or_default();
        PackedFloat32Array::from(flat)
    }

    #[func]
    fn node_visible(&self) -> PackedByteArray {
        let Some(scene) = self.scene.as_ref() else { return PackedByteArray::new() };
        let nodes = &scene.manifest().nodes;
        let mut parents = vec![None; nodes.len()];
        for (i, node) in nodes.iter().enumerate() {
            for &child in &node.children {
                if let Some(slot) = parents.get_mut(child) {
                    *slot = Some(i);
                }
            }
        }
        let flags: Vec<u8> = (0..nodes.len())
            .map(|start| {
                let mut at = Some(start);
                let mut hops = 0;
                while let Some(i) = at {
                    if !nodes[i].visible || hops > nodes.len() {
                        return 0;
                    }
                    at = parents[i];
                    hops += 1;
                }
                1
            })
            .collect();
        PackedByteArray::from(flags)
    }

    #[func]
    fn generators(&self) -> VarArray {
        let mut out = VarArray::new();
        let Some(scene) = self.scene.as_ref() else { return out };
        for g in scene.generators() {
            let mut modules = VarArray::new();
            for m in &g.modules {
                let mut entry = VarDictionary::new();
                put(&mut entry, "symbol", GString::from(m.symbol.as_str()));
                put(&mut entry, "datablock", GString::from(m.datablock.as_str()));
                put(&mut entry, "count", m.transforms.len() as i64);
                modules.push(&entry.to_variant());
            }
            let mut entry = VarDictionary::new();
            put(&mut entry, "id", GString::from(g.id.as_str()));
            put(&mut entry, "node", GString::from(g.node.as_str()));
            put(&mut entry, "modules", modules);
            out.push(&entry.to_variant());
        }
        out
    }

    #[func]
    fn module_buffer(&self, generator_id: GString, symbol: GString) -> PackedFloat32Array {
        let mut buffer: Vec<f32> = Vec::new();
        if let Some(module) = self.module(&generator_id, &symbol) {
            buffer.reserve(module.transforms.len() * 12);
            for m in &module.transforms {
                buffer.extend_from_slice(&[m[0], m[4], m[8], m[12], m[1], m[5], m[9], m[13], m[2], m[6], m[10], m[14]]);
            }
        }
        PackedFloat32Array::from(buffer)
    }

    #[func]
    fn module_transforms(&self, generator_id: GString, symbol: GString) -> PackedFloat32Array {
        let flat: Vec<f32> = self
            .module(&generator_id, &symbol)
            .map(|m| m.transforms.iter().flatten().copied().collect())
            .unwrap_or_default();
        PackedFloat32Array::from(flat)
    }

    #[func]
    fn module_colors(&self, generator_id: GString, symbol: GString) -> PackedFloat32Array {
        let flat: Vec<f32> = self
            .module(&generator_id, &symbol)
            .map(|m| m.colors.iter().flatten().copied().collect())
            .unwrap_or_default();
        PackedFloat32Array::from(flat)
    }

    #[func]
    fn instance_count(&self, cloner_id: GString) -> i64 {
        self.scene
            .as_ref()
            .map_or(0, |scene| scene.instance_count(&cloner_id.to_string()) as i64)
    }

    #[func]
    fn instances(&self, cloner_id: GString) -> PackedFloat32Array {
        let flat: Vec<f32> = self
            .scene
            .as_ref()
            .map(|scene| scene.instances(&cloner_id.to_string()))
            .unwrap_or_default()
            .into_iter()
            .flatten()
            .collect();
        PackedFloat32Array::from(flat)
    }

    #[func]
    fn set_binding(&mut self, id: GString, value: Variant) -> bool {
        let Some(value) = variant_value(&value) else {
            godot_error!("SKCore.set_binding {id}: unsupported value type");
            return false;
        };
        let Some(scene) = self.scene.as_mut() else { return false };
        match scene.set_binding(&id.to_string(), value) {
            Ok(()) => true,
            Err(error) => {
                godot_error!("SKCore.set_binding: {error}");
                false
            }
        }
    }

    #[func]
    fn fire(&mut self, id: GString) -> bool {
        let Some(scene) = self.scene.as_mut() else { return false };
        match scene.fire(&id.to_string()) {
            Ok(()) => true,
            Err(error) => {
                godot_error!("SKCore.fire: {error}");
                false
            }
        }
    }

    #[func]
    fn binding(&self, id: GString) -> Variant {
        self.scene
            .as_ref()
            .and_then(|s| s.binding(&id.to_string()))
            .map_or_else(Variant::nil, |v| value_variant(&v))
    }

    #[func]
    fn bindings(&self) -> VarDictionary {
        let mut out = VarDictionary::new();
        if let Some(scene) = self.scene.as_ref() {
            for (id, value) in scene.bindings() {
                put(&mut out, &id, value_variant(&value));
            }
        }
        out
    }

    #[func]
    fn take_events(&mut self) -> PackedStringArray {
        let names: Vec<GString> = self
            .scene
            .as_mut()
            .map(|s| s.take_events().into_iter().map(|e| GString::from(e.name.as_str())).collect())
            .unwrap_or_default();
        PackedStringArray::from(names)
    }

    #[func]
    fn layer_states(&self) -> VarDictionary {
        let mut out = VarDictionary::new();
        if let Some(scene) = self.scene.as_ref() {
            for (layer, state) in scene.layer_states() {
                put(&mut out, &layer, GString::from(state.as_str()));
            }
        }
        out
    }

    #[func]
    fn properties(&self) -> VarDictionary {
        let mut out = VarDictionary::new();
        if let Some(scene) = self.scene.as_ref() {
            for (pointer, value) in scene.properties() {
                put(&mut out, &pointer, value_variant(&value));
            }
        }
        out
    }

    #[func]
    fn sphere_mesh(&self, radius: f64, longitude_segments: i64, latitude_segments: i64) -> VarDictionary {
        mesh_dict(procedural::sphere(radius as f32, longitude_segments.max(0) as u32, latitude_segments.max(0) as u32))
    }

    #[func]
    fn plane_mesh(&self, width: f64, depth: f64, segments_x: i64, segments_y: i64, orientation: GString) -> VarDictionary {
        mesh_dict(procedural::plane(
            [width as f32, depth as f32],
            [segments_x.max(0) as u32, segments_y.max(0) as u32],
            &orientation.to_string(),
        ))
    }
}
