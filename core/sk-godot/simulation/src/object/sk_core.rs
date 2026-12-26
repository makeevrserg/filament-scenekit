#![expect(
    clippy::disallowed_types,
    reason = "godot_api macro expansion emits sibling items referencing std::sync::Mutex"
)]

use crate::model::{FrameSnapshot, ModuleSnapshot};
use crate::util::{
    MeshBuffersExt, convert_advance_seconds, decode_le_floats, pack_multimesh_transforms,
};
use godot::builtin::{
    GString, PackedByteArray, PackedFloat32Array, PackedStringArray, VarArray, VarDictionary,
    Variant,
};
use godot::global::godot_error;
use godot::register::{GodotClass, godot_api};
use sk_api::frame::util::select_span_slice;
use sk_api::session::model::Session;
use sk_api::v1::command::Action;
use sk_api::v1::{Command, Fire, Frame, Reset};
use sk_core::procedural::util::{build_plane_mesh, build_sphere_mesh};
use sk_godot_scriptvalue::util::{
    GeneratorOutputExt, NamedBindingExt, ValueExt, build_layer_states_dictionary,
    build_properties_dictionary, find_variant_action, resolve_duration,
};
use std::time::Duration;

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted, rename = SKCore)]
pub struct SkCore {
    session: Option<Session>,
    frame: Option<Frame>,
    events: Vec<String>,
}

impl SkCore {
    fn refresh_frame(&mut self) {
        if self.frame.is_some() {
            return;
        }
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let mut frame = session.update_frame(true).frame.clone();
        self.events
            .extend(frame.events.drain(..).map(|event| event.name));
        self.frame = Some(frame);
    }

    fn find_current_frame(&mut self) -> Option<FrameSnapshot<'_>> {
        self.refresh_frame();
        Some(FrameSnapshot {
            frame: self.frame.as_ref()?,
            data: self.session.as_ref()?.frame_data(),
        })
    }

    fn find_module_frame(
        &mut self,
        generator_id: &GString,
        symbol: &GString,
    ) -> Option<ModuleSnapshot<'_>> {
        let generator_name = generator_id.to_string();
        let symbol_name = symbol.to_string();
        let generators = self.session.as_ref()?.scene().generators();
        let generator_index = generators
            .iter()
            .position(|generator| generator.id == generator_name)?;
        let module_index = generators[generator_index]
            .modules
            .iter()
            .position(|module| module.symbol == symbol_name)?;
        let snapshot = self.find_current_frame()?;
        let module = snapshot
            .frame
            .generators
            .get(generator_index)?
            .modules
            .get(module_index)?;
        Some(ModuleSnapshot {
            module,
            data: snapshot.data,
        })
    }

    fn apply_action(&mut self, action: Action, method: &str) -> bool {
        self.frame = None;
        let Some(session) = self.session.as_mut() else {
            return false;
        };
        match session.apply(Command {
            action: Some(action),
        }) {
            Ok(()) => true,
            Err(error) => {
                godot_error!("SKCore.{method}: {error}");
                false
            }
        }
    }

    const MIN_ADVANCE_STEP: Duration = Duration::from_micros(100);
    const ADVANCE_EPSILON: Duration = Duration::from_nanos(1);
    const MAX_ADVANCE_STEPS: usize = 20_000;
}

#[godot_api]
impl SkCore {
    #[func]
    pub fn load_json(&mut self, json: GString) -> bool {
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
    pub fn reset(&mut self) -> bool {
        self.apply_action(Action::Reset(Reset {}), "reset")
    }

    #[func]
    pub fn tick(&mut self, dt: f64) {
        self.frame = None;
        if let Some(session) = self.session.as_mut() {
            session.tick(resolve_duration(dt));
        }
    }

    #[func]
    fn advance(&mut self, seconds: f64, step: f64) {
        self.frame = None;
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let step = convert_advance_seconds(step).max(Self::MIN_ADVANCE_STEP);
        let mut remaining = convert_advance_seconds(seconds);
        for _ in 0..Self::MAX_ADVANCE_STEPS {
            if remaining <= Self::ADVANCE_EPSILON {
                break;
            }
            let dt = step.min(remaining);
            session.tick(dt);
            remaining -= dt;
        }
    }

    #[func]
    pub fn time(&self) -> f64 {
        self.session
            .as_ref()
            .map_or(0.0, |session| session.scene().time().as_secs_f64())
    }

    #[func]
    fn node_count(&self) -> i64 {
        self.session
            .as_ref()
            .map_or(0, |session| session.scene().manifest().nodes.len() as i64)
    }

    #[func]
    pub fn node_worlds(&mut self) -> PackedFloat32Array {
        let values = self
            .find_current_frame()
            .map(|snapshot| {
                let bytes = select_span_slice(snapshot.frame.node_worlds.as_ref(), snapshot.data);
                decode_le_floats(bytes)
            })
            .unwrap_or_default();
        PackedFloat32Array::from(values)
    }

    #[func]
    pub fn node_visible(&mut self) -> PackedByteArray {
        let values = self
            .find_current_frame()
            .map(|snapshot| snapshot.frame.node_visible.clone())
            .unwrap_or_default();
        PackedByteArray::from(values)
    }

    #[func]
    pub fn generators(&mut self) -> VarArray {
        let Some(session) = self.session.as_ref() else {
            return VarArray::new();
        };
        session.scene().generators().to_var_array()
    }

    #[func]
    pub fn module_buffer(&mut self, generator_id: GString, symbol: GString) -> PackedFloat32Array {
        let values = self
            .find_module_frame(&generator_id, &symbol)
            .map(|snapshot| {
                let bytes = select_span_slice(snapshot.module.transforms.as_ref(), snapshot.data);
                pack_multimesh_transforms(bytes)
            })
            .unwrap_or_default();
        PackedFloat32Array::from(values)
    }

    #[func]
    fn module_transforms(&mut self, generator_id: GString, symbol: GString) -> PackedFloat32Array {
        let values = self
            .find_module_frame(&generator_id, &symbol)
            .map(|snapshot| {
                let bytes = select_span_slice(snapshot.module.transforms.as_ref(), snapshot.data);
                decode_le_floats(bytes)
            })
            .unwrap_or_default();
        PackedFloat32Array::from(values)
    }

    #[func]
    fn module_colors(&mut self, generator_id: GString, symbol: GString) -> PackedFloat32Array {
        let values = self
            .find_module_frame(&generator_id, &symbol)
            .map(|snapshot| {
                let bytes = select_span_slice(snapshot.module.colors.as_ref(), snapshot.data);
                decode_le_floats(bytes)
            })
            .unwrap_or_default();
        PackedFloat32Array::from(values)
    }

    #[func]
    fn instance_count(&self, cloner_id: GString) -> i64 {
        self.session.as_ref().map_or(0, |session| {
            session.scene().count_instances(&cloner_id.to_string()) as i64
        })
    }

    #[func]
    fn instances(&self, cloner_id: GString) -> PackedFloat32Array {
        let flat: Vec<f32> = self
            .session
            .as_ref()
            .map(|session| session.scene().collect_instances(&cloner_id.to_string()))
            .unwrap_or_default()
            .into_iter()
            .flatten()
            .collect();
        PackedFloat32Array::from(flat)
    }

    #[func]
    pub fn set_binding(&mut self, id: GString, value: Variant) -> bool {
        let Some(action) = find_variant_action(id.to_string(), &value) else {
            godot_error!("SKCore.set_binding {id}: unsupported value type");
            return false;
        };
        self.apply_action(action, "set_binding")
    }

    #[func]
    pub fn fire(&mut self, id: GString) -> bool {
        self.apply_action(Action::Fire(Fire { id: id.to_string() }), "fire")
    }

    #[func]
    fn binding(&self, id: GString) -> Variant {
        self.session
            .as_ref()
            .and_then(|session| session.scene().find_binding(&id.to_string()))
            .map_or_else(Variant::nil, |value| value.to_variant())
    }

    #[func]
    fn bindings(&self) -> VarDictionary {
        let Some(session) = self.session.as_ref() else {
            return VarDictionary::new();
        };
        session.scene().collect_bindings().to_var_dictionary()
    }

    #[func]
    pub fn take_events(&mut self) -> PackedStringArray {
        self.refresh_frame();
        let names: Vec<GString> = self.events.iter().map(GString::from).collect();
        self.events.clear();
        PackedStringArray::from(names)
    }

    #[func]
    pub fn layer_states(&mut self) -> VarDictionary {
        let Some(session) = self.session.as_ref() else {
            return VarDictionary::new();
        };
        build_layer_states_dictionary(session.scene().select_current_layer_states())
    }

    #[func]
    pub fn properties(&self) -> VarDictionary {
        let Some(session) = self.session.as_ref() else {
            return VarDictionary::new();
        };
        build_properties_dictionary(session.scene().select_property_refs())
    }

    #[func]
    pub fn sphere_mesh(
        &self,
        radius: f64,
        longitude_segments: i64,
        latitude_segments: i64,
    ) -> VarDictionary {
        let mesh = build_sphere_mesh(
            radius as f32,
            longitude_segments.max(0) as u32,
            latitude_segments.max(0) as u32,
        );
        mesh.to_dictionary()
    }

    #[func]
    pub fn plane_mesh(
        &self,
        width: f64,
        depth: f64,
        segments_x: i64,
        segments_y: i64,
        orientation: GString,
    ) -> VarDictionary {
        let mesh = build_plane_mesh(
            [width as f32, depth as f32],
            [segments_x.max(0) as u32, segments_y.max(0) as u32],
            &orientation.to_string(),
        );
        mesh.to_dictionary()
    }
}
