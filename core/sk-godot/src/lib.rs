use godot::prelude::*;
use sk_api::Session;
use sk_api::v1::command::Action;
use sk_api::v1::{Command, Fire, Frame, ModuleFrame, Reset, SetBool, SetNumber, SetText, Span, property};
use sk_core::{Value, procedural};

#[allow(unsafe_code, reason = "gdext requires the entry point trait to be implemented as unsafe; there is no safe form")]
mod entry {
    use godot::prelude::*;

    struct SceneKitExtension;

    #[gdextension]
    unsafe impl ExtensionLibrary for SceneKitExtension {}
}

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted, rename = SKCore)]
struct SkCore {
    session: Option<Session>,
    frame: Option<Frame>,
    data: Vec<u8>,
    events: Vec<String>,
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

fn property_variant(value: &property::Value) -> Variant {
    match value {
        property::Value::Number(n) => n.to_variant(),
        property::Value::Flag(b) => b.to_variant(),
        property::Value::Text(s) => GString::from(s.as_str()).to_variant(),
        property::Value::Vector(v) => PackedFloat32Array::from(v.components.iter().map(|x| *x as f32).collect::<Vec<f32>>()).to_variant(),
    }
}

fn variant_action(id: String, value: &Variant) -> Option<Action> {
    let kind = value.get_type();
    if kind == VariantType::BOOL {
        Some(Action::SetBool(SetBool { id, value: value.to::<bool>() }))
    } else if kind == VariantType::INT {
        Some(Action::SetNumber(SetNumber { id, value: value.to::<i64>() as f64 }))
    } else if kind == VariantType::FLOAT {
        Some(Action::SetNumber(SetNumber { id, value: value.to::<f64>() }))
    } else if kind == VariantType::STRING || kind == VariantType::STRING_NAME {
        Some(Action::SetText(SetText { id, value: value.stringify().to_string() }))
    } else {
        None
    }
}

fn floats(bytes: &[u8]) -> Vec<f32> {
    bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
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
    fn current(&mut self) -> Option<(&Frame, &[u8])> {
        if self.frame.is_none() {
            let mut frame = self.session.as_mut()?.frame(true, &mut self.data);
            self.events.extend(frame.events.drain(..).map(|event| event.name));
            self.frame = Some(frame);
        }
        Some((self.frame.as_ref()?, self.data.as_slice()))
    }

    fn module(&mut self, generator_id: &GString, symbol: &GString) -> Option<(&ModuleFrame, &[u8])> {
        let (generator_id, symbol) = (generator_id.to_string(), symbol.to_string());
        let (frame, data) = self.current()?;
        let module = frame.generators.iter().find(|g| g.id == generator_id)?.modules.iter().find(|m| m.symbol == symbol)?;
        Some((module, data))
    }

    fn apply(&mut self, action: Action, method: &str) -> bool {
        self.frame = None;
        let Some(session) = self.session.as_mut() else { return false };
        match session.apply(Command { action: Some(action) }) {
            Ok(()) => true,
            Err(error) => {
                godot_error!("SKCore.{method}: {error}");
                false
            }
        }
    }
}

#[godot_api]
impl SkCore {
    #[func]
    fn load_json(&mut self, json: GString) -> bool {
        self.frame = None;
        self.events.clear();
        match Session::load(json.to_string()) {
            Ok(session) => {
                self.session = Some(session);
                true
            }
            Err(error) => {
                godot_error!("SKCore.load_json: {error}");
                self.session = None;
                false
            }
        }
    }

    #[func]
    fn is_loaded(&self) -> bool {
        self.session.is_some()
    }

    #[func]
    fn reset(&mut self) -> bool {
        self.apply(Action::Reset(Reset {}), "reset")
    }

    #[func]
    fn tick(&mut self, dt: f64) {
        self.frame = None;
        if let Some(session) = self.session.as_mut() {
            session.tick(dt as f32);
        }
    }

    #[func]
    fn advance(&mut self, seconds: f64, step: f64) {
        self.frame = None;
        let Some(session) = self.session.as_mut() else { return };
        let step = step.max(1e-4);
        let mut left = seconds.max(0.0);
        let mut guard = 0;
        while left > 1e-9 && guard < 20_000 {
            let dt = step.min(left);
            session.tick(dt as f32);
            left -= dt;
            guard += 1;
        }
    }

    #[func]
    fn time(&self) -> f64 {
        self.session.as_ref().map_or(0.0, |s| s.scene().time())
    }

    #[func]
    fn node_count(&self) -> i64 {
        self.session.as_ref().map_or(0, |s| s.scene().manifest().nodes.len() as i64)
    }

    #[func]
    fn node_worlds(&mut self) -> PackedFloat32Array {
        PackedFloat32Array::from(self.current().map(|(f, data)| floats(Span::slice(f.node_worlds.as_ref(), data))).unwrap_or_default())
    }

    #[func]
    fn node_visible(&mut self) -> PackedByteArray {
        PackedByteArray::from(self.current().map(|(f, _)| f.node_visible.clone()).unwrap_or_default())
    }

    #[func]
    fn generators(&mut self) -> VarArray {
        let mut out = VarArray::new();
        let Some((frame, _)) = self.current() else { return out };
        for g in &frame.generators {
            let mut modules = VarArray::new();
            for m in &g.modules {
                let mut entry = VarDictionary::new();
                put(&mut entry, "symbol", GString::from(m.symbol.as_str()));
                put(&mut entry, "datablock", GString::from(m.datablock.as_str()));
                put(&mut entry, "count", i64::from(m.count));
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
    fn module_buffer(&mut self, generator_id: GString, symbol: GString) -> PackedFloat32Array {
        let mut buffer: Vec<f32> = Vec::new();
        if let Some((module, data)) = self.module(&generator_id, &symbol) {
            let transforms = floats(Span::slice(module.transforms.as_ref(), data));
            buffer.reserve(transforms.len() / 16 * 12);
            for m in transforms.chunks_exact(16) {
                buffer.extend_from_slice(&[m[0], m[4], m[8], m[12], m[1], m[5], m[9], m[13], m[2], m[6], m[10], m[14]]);
            }
        }
        PackedFloat32Array::from(buffer)
    }

    #[func]
    fn module_transforms(&mut self, generator_id: GString, symbol: GString) -> PackedFloat32Array {
        PackedFloat32Array::from(self.module(&generator_id, &symbol).map(|(m, data)| floats(Span::slice(m.transforms.as_ref(), data))).unwrap_or_default())
    }

    #[func]
    fn module_colors(&mut self, generator_id: GString, symbol: GString) -> PackedFloat32Array {
        PackedFloat32Array::from(self.module(&generator_id, &symbol).map(|(m, data)| floats(Span::slice(m.colors.as_ref(), data))).unwrap_or_default())
    }

    #[func]
    fn instance_count(&self, cloner_id: GString) -> i64 {
        self.session
            .as_ref()
            .map_or(0, |session| session.scene().instance_count(&cloner_id.to_string()) as i64)
    }

    #[func]
    fn instances(&self, cloner_id: GString) -> PackedFloat32Array {
        let flat: Vec<f32> = self
            .session
            .as_ref()
            .map(|session| session.scene().instances(&cloner_id.to_string()))
            .unwrap_or_default()
            .into_iter()
            .flatten()
            .collect();
        PackedFloat32Array::from(flat)
    }

    #[func]
    fn set_binding(&mut self, id: GString, value: Variant) -> bool {
        let Some(action) = variant_action(id.to_string(), &value) else {
            godot_error!("SKCore.set_binding {id}: unsupported value type");
            return false;
        };
        self.apply(action, "set_binding")
    }

    #[func]
    fn fire(&mut self, id: GString) -> bool {
        self.apply(Action::Fire(Fire { id: id.to_string() }), "fire")
    }

    #[func]
    fn binding(&self, id: GString) -> Variant {
        self.session
            .as_ref()
            .and_then(|s| s.scene().binding(&id.to_string()))
            .map_or_else(Variant::nil, |v| value_variant(&v))
    }

    #[func]
    fn bindings(&self) -> VarDictionary {
        let mut out = VarDictionary::new();
        if let Some(session) = self.session.as_ref() {
            for (id, value) in session.scene().bindings() {
                put(&mut out, &id, value_variant(&value));
            }
        }
        out
    }

    #[func]
    fn take_events(&mut self) -> PackedStringArray {
        self.current();
        let names: Vec<GString> = self.events.drain(..).map(|name| GString::from(name.as_str())).collect();
        PackedStringArray::from(names)
    }

    #[func]
    fn layer_states(&mut self) -> VarDictionary {
        let mut out = VarDictionary::new();
        if let Some((frame, _)) = self.current() {
            for state in &frame.layer_states {
                put(&mut out, &state.layer, GString::from(state.state.as_str()));
            }
        }
        out
    }

    #[func]
    fn properties(&mut self) -> VarDictionary {
        let mut out = VarDictionary::new();
        if let Some((frame, _)) = self.current() {
            for p in &frame.properties {
                if let Some(value) = p.value.as_ref() {
                    put(&mut out, &p.pointer, property_variant(value));
                }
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
