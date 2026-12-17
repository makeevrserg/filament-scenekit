#![expect(
    clippy::disallowed_types,
    reason = "godot_api macro expansion emits sibling items referencing std::sync::Mutex"
)]

use crate::godot::SkExporter;
use crate::model::{ExporterState, ScriptValueError};
use crate::util::{ObjectExt, VarDictionaryExt, VariantExt, format_script_text};
use godot::builtin::{
    Color, GString, NodePath, StringName, VarArray, VarDictionary, Variant, VariantType, Vector2,
    Vector3, varray, vdict,
};
use godot::classes::animation::{FindMode, InterpolationType, LoopMode, TrackType, UpdateMode};
use godot::classes::{Animation, AnimationPlayer, Node, Object};
use godot::global::{absf, godot_error, is_zero_approx};
use godot::meta::ToGodot;
use godot::obj::{EngineEnum, Gd};
use godot::register::{GodotClass, godot_api};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted, rename = SKTimelines)]
pub(crate) struct SkTimelines {
    #[var(get = read_clip_ids, set = replace_clip_ids)]
    clip_ids: VarDictionary,
    #[var(get = read_durations, set = replace_durations)]
    durations: VarDictionary,
}

#[godot_api]
impl SkTimelines {
    #[func]
    fn read_clip_ids(&self) -> VarDictionary {
        self.clip_ids.clone()
    }

    #[func]
    fn replace_clip_ids(&mut self, clip_ids: VarDictionary) {
        self.clip_ids = clip_ids;
    }

    #[func]
    fn read_durations(&self) -> VarDictionary {
        self.durations.clone()
    }

    #[func]
    fn replace_durations(&mut self, durations: VarDictionary) {
        self.durations = durations;
    }

    #[func]
    fn build(
        &self,
        exporter: Option<Gd<SkExporter>>,
        player: Option<Gd<AnimationPlayer>>,
    ) -> VarArray {
        let Some(exporter) = exporter else {
            godot_error!("SKTimelines.build: exporter is null");
            return VarArray::new();
        };
        let state = exporter.bind().share_state();
        let mut clip_ids = self.clip_ids.clone();
        let mut durations = self.durations.clone();
        Self::build_timelines(&state, &mut clip_ids, &mut durations, player).unwrap_or_else(
            |error| {
                godot_error!("SKTimelines.build: {error}");
                VarArray::new()
            },
        )
    }
}

impl SkTimelines {
    fn split_component(subs: &mut Vec<String>) -> i64 {
        let is_material_pair = subs.len() == 2 && subs[0] == "material";
        if subs.len() < 2 || is_material_pair {
            return -1;
        }
        let component = match subs.last().map(String::as_str) {
            Some("x" | "r") => 0,
            Some("y" | "g") => 1,
            Some("z" | "b") => 2,
            Some("a") => 3,
            _ => return -1,
        };
        subs.pop();
        component
    }

    fn append_component(property: &str, component: i64) -> String {
        if component < 0 {
            property.to_owned()
        } else {
            format!("{property}/{component}")
        }
    }

    fn resolve_material_node_property(
        material: &Gd<Object>,
        selector: &GString,
        input_parts: &[String],
    ) -> Result<Option<String>, ScriptValueError> {
        let index = selector.to_int();
        let nodes = material.read_property("nodes").to_script_array()?;
        let is_outside = index < 0 || index as usize >= nodes.len();
        if is_outside {
            return Ok(None);
        }
        let Some(graph_node) = nodes
            .get(index as usize)
            .and_then(|graph_node| graph_node.to_object())
        else {
            return Ok(None);
        };
        let mut input = input_parts.join("/");
        if !input.starts_with("inputs/") {
            input = format!("inputs/{input}");
        }
        let node_id = graph_node.read_property("id").stringify();
        Ok(Some(format!("nodes/{node_id}/{input}")))
    }

    fn build_mapping(target: &str, property: &str) -> VarDictionary {
        vdict! { "target" => &GString::from(target), "property" => &GString::from(property) }
    }

    fn resolve_material_target(
        state: &Rc<RefCell<ExporterState>>,
        material: &Gd<Object>,
        rest: &[String],
        component: i64,
    ) -> Result<VarDictionary, ScriptValueError> {
        let has_material = state
            .borrow()
            .find_material_id(material.instance_id())
            .is_some();
        if rest.is_empty() || !has_material {
            return Ok(VarDictionary::new());
        }
        let mut property = rest.join("/");
        let selector = rest
            .get(1)
            .map(|selector| GString::from(selector.as_str()))
            .unwrap_or_default();
        if rest[0] == "nodes" && rest.len() >= 3 && selector.is_valid_int() {
            let inputs = &rest[2..];
            let node_property = Self::resolve_material_node_property(material, &selector, inputs)?;
            let Some(node_property) = node_property else {
                return Ok(VarDictionary::new());
            };
            property = node_property;
        }
        let material_id = SkExporter::assign_material_id(state, Some(material));
        let mut out = Self::build_mapping(&format!("/materialOverrides/{material_id}"), &property);
        if component < 0 {
            return Ok(out);
        }
        let base = material.read_property(&property);
        if base.get_type() != VariantType::VECTOR3 || component > 2 {
            let text = GString::from(&format!(
                "material component tracks only work on vec3 inputs ({property})"
            ));
            SkExporter::push_warning(state, &text);
            return Ok(VarDictionary::new());
        }
        out.set("component", component);
        out.set("combine", true);
        out.set("base", &base);
        Ok(out)
    }

    fn resolve_root_target(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node>,
        subs: &[String],
        component: i64,
    ) -> Result<VarDictionary, ScriptValueError> {
        let head = subs[0].as_str();
        if head == "render" && subs.len() >= 2 {
            let property = Self::append_component(&subs[1..].join("/"), component);
            let snake = SkExporter::call_util(state, "snake_path", &[property.to_variant()])?;
            return Ok(vdict! { "target" => "/render_settings", "property" => &snake });
        }
        if !node.is_script_class("SKScene") {
            return Ok(VarDictionary::new());
        }
        let mut material = None;
        let mut rest = &subs[1..];
        if head == "materials" && subs.len() >= 3 {
            let selector = GString::from(subs[1].as_str());
            let materials = node.read_property("materials").to_script_array()?;
            if selector.is_valid_int() {
                let index = selector.to_int();
                let is_inside = index >= 0 && (index as usize) < materials.len();
                if is_inside {
                    material = materials
                        .get(index as usize)
                        .and_then(|material| material.to_object());
                }
            }
            rest = &subs[2..];
        } else if head.starts_with("material_") || head.starts_with("material/") {
            let held = node.read_property(head);
            if held.is_script_object("SKMaterial") {
                material = held.to_object();
            }
        }
        match material {
            Some(material) => Self::resolve_material_target(state, &material, rest, component),
            None => Ok(VarDictionary::new()),
        }
    }

    fn resolve_transform_target(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node>,
        head: &str,
        component: i64,
    ) -> Result<VarDictionary, ScriptValueError> {
        let mut property = if head == "position" {
            "translation".to_owned()
        } else {
            head.to_owned()
        };
        if component >= 0 {
            let Some(axis) = ["x", "y", "z"].get(component as usize) else {
                godot_error!(
                    "SKTimelines._map_property: index {component} out of bounds of the axes \"xyz\""
                );
                return Ok(VarDictionary::new());
            };
            property = format!("{property}.{axis}");
        }
        let uid = state.borrow().read_uid(node.instance_id());
        Ok(Self::build_mapping(&format!("/node/{uid}"), &property))
    }

    fn resolve_mesh_target(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node>,
        subs: &[String],
        component: i64,
    ) -> Result<VarDictionary, ScriptValueError> {
        let head = subs[0].as_str();
        let datablock = (head == "datablock" && subs.len() >= 2)
            .then(|| node.read_property("datablock").to_object())
            .flatten();
        if let Some(datablock) = datablock {
            let uid = datablock.read_property("uid").stringify();
            let procedural = format!("procedural/{}", subs[1..].join("/"));
            let property = Self::append_component(&procedural, component);
            return Ok(Self::build_mapping(
                &format!("/datablocks/{uid}"),
                &property,
            ));
        }
        let material = (head == "material" && subs.len() >= 2)
            .then(|| node.read_property("material").to_object())
            .flatten();
        if let Some(material) = material {
            return Self::resolve_material_target(state, &material, &subs[1..], component);
        }
        Ok(VarDictionary::new())
    }

    fn resolve_block_target(
        node: &Gd<Node>,
        kind: &str,
        id: &str,
        subs: &[String],
        component: i64,
    ) -> Result<VarDictionary, ScriptValueError> {
        let head = subs[0].as_str();
        let prefix = match kind {
            "effector" => "/effectors/",
            "field" => "/fields/",
            "cloner" => "/generators/",
            _ => "/deformers/",
        };
        let mut property = head.to_owned();
        if kind == "field" && head == "remap" && subs.len() >= 2 {
            property = format!("remap/{}", subs[1..].join("/"));
        } else if let Some(schema) = node.call_script_method("param_schema", &[])?.to_object() {
            let index = schema.read_property("index").to_script_dictionary()?;
            if let Some(entry) = index.get(head) {
                property = entry
                    .to_script_dictionary()?
                    .read_entry("path")?
                    .stringify()
                    .to_string();
            }
        }
        Ok(Self::build_mapping(
            &format!("{prefix}{id}"),
            &Self::append_component(&property, component),
        ))
    }

    fn resolve_property_target(
        state: &Rc<RefCell<ExporterState>>,
        node: &Gd<Node>,
        subs: &[String],
        component: i64,
    ) -> Result<VarDictionary, ScriptValueError> {
        let head = subs[0].as_str();
        let root = state.borrow().root.clone();
        let is_root = root.is_some_and(|root| root.instance_id() == node.instance_id());
        if is_root {
            return Self::resolve_root_target(state, node, subs, component);
        }
        let kind = state.borrow().read_kind(node.instance_id());
        if kind.is_empty() {
            return Ok(VarDictionary::new());
        }
        if ["position", "rotation", "scale", "visible"].contains(&head) {
            return Self::resolve_transform_target(state, node, head, component);
        }
        let id = state.borrow().read_id(node.instance_id());
        let joined = subs.join("/");
        match kind.as_str() {
            "mesh" => Self::resolve_mesh_target(state, node, subs, component),
            "effector" | "field" | "cloner" | "deformer" => {
                Self::resolve_block_target(node, &kind, &id, subs, component)
            }
            "light" => Ok(Self::build_mapping(
                &format!("/lights/{id}"),
                &Self::append_component(head, component),
            )),
            "camera" => {
                let is_fov = head == "fov";
                let property = if is_fov { "yfov" } else { head };
                let scale = if is_fov {
                    std::f64::consts::PI / 180.0
                } else {
                    1.0
                };
                let mut mapping = Self::build_mapping(
                    &format!("/cameras/{id}"),
                    &Self::append_component(property, component),
                );
                mapping.set("scale", scale);
                Ok(mapping)
            }
            "lsystem" => Ok(Self::build_mapping(
                &format!("/generators/{id}"),
                &Self::append_component(&joined, component),
            )),
            _ => Ok(VarDictionary::new()),
        }
    }

    fn resolve_track_target(
        state: &Rc<RefCell<ExporterState>>,
        base: Option<&Gd<Node>>,
        path: &NodePath,
    ) -> Result<VarDictionary, ScriptValueError> {
        let names = path.get_concatenated_names().to_string();
        let node = match base {
            Some(base) if names.is_empty() => Some(base.clone()),
            Some(base) => base.get_node_or_null(&NodePath::from(names.as_str())),
            None => None,
        };
        let Some(node) = node else {
            SkExporter::push_warning(
                state,
                &GString::from(&format!("track {path}: node not found")),
            );
            return Ok(VarDictionary::new());
        };
        let mut subs: Vec<String> = Vec::new();
        if path.get_subname_count() > 0 {
            let subnames = path.get_concatenated_subnames().to_string();
            subs = subnames.split(':').map(str::to_owned).collect();
        }
        if subs.is_empty() {
            SkExporter::push_warning(state, &GString::from(&format!("track {path}: no property")));
            return Ok(VarDictionary::new());
        }
        let component = Self::split_component(&mut subs);
        let mapped = Self::resolve_property_target(state, &node, &subs, component)?;
        if mapped.is_empty() {
            let text = GString::from(&format!("track {path}: property is not exported"));
            SkExporter::push_warning(state, &text);
        }
        Ok(mapped)
    }

    fn add_combo_track(
        combos: &mut VarDictionary,
        mapped: &VarDictionary,
        track: i32,
    ) -> Result<(), ScriptValueError> {
        let combo_key = format_script_text(
            "%s|%s",
            &varray![
                &mapped.read_entry("target")?,
                &mapped.read_entry("property")?
            ],
        )?;
        if !combos.contains_key(&combo_key) {
            let combo = vdict! { "mapped" => mapped, "tracks" => &VarDictionary::new() };
            combos.set(&combo_key, &combo);
        }
        let combo = combos
            .read_entry(&combo_key.to_string())?
            .to_script_dictionary()?;
        let mut tracks = combo.read_entry("tracks")?.to_script_dictionary()?;
        tracks.set(&mapped.read_entry("component")?, i64::from(track));
        Ok(())
    }

    fn build_bezier_keys(animation: &Gd<Animation>, track: i32, scale: f64) -> VarArray {
        let mut keys = VarArray::new();
        for key in 0..animation.track_get_key_count(track) {
            let value = f64::from(animation.bezier_track_get_key_value(track, key)) * scale;
            let handle_in = animation.bezier_track_get_key_in_handle(track, key);
            let handle_out = animation.bezier_track_get_key_out_handle(track, key);
            let tangent_in = vdict! {
                "dt" => f64::from(handle_in.x),
                "dv" => f64::from(handle_in.y) * scale,
            };
            let tangent_out = vdict! {
                "dt" => f64::from(handle_out.x),
                "dv" => f64::from(handle_out.y) * scale,
            };
            keys.push(&vdict! {
                "time" => animation.track_get_key_time(track, key),
                "value" => &vdict! { "kind" => "number", "value" => value },
                "interpolation" => "spline",
                "tangentMode" => "custom",
                "tangentIn" => &tangent_in,
                "tangentOut" => &tangent_out,
            });
        }
        keys
    }

    fn convert_value(raw: &Variant, scale: f64) -> Result<VarDictionary, ScriptValueError> {
        let value_type = raw.get_type();
        if value_type == VariantType::FLOAT || value_type == VariantType::INT {
            let value = raw.to_script_float()? * scale;
            return Ok(vdict! { "kind" => "number", "value" => value });
        }
        if value_type == VariantType::BOOL {
            return Ok(vdict! { "kind" => "bool", "value" => raw });
        }
        if value_type == VariantType::VECTOR3 {
            let vector = raw.try_to::<Vector3>().unwrap_or_default();
            let components = varray![
                f64::from(vector.x),
                f64::from(vector.y),
                f64::from(vector.z),
            ];
            return Ok(vdict! { "kind" => "vec3", "value" => &components });
        }
        if value_type == VariantType::COLOR {
            let color = raw.try_to::<Color>().unwrap_or_default();
            let components = vdict! {
                "r" => f64::from(color.r),
                "g" => f64::from(color.g),
                "b" => f64::from(color.b),
            };
            return Ok(vdict! { "kind" => "color", "value" => &components });
        }
        Ok(VarDictionary::new())
    }

    fn build_value_keys(
        state: &Rc<RefCell<ExporterState>>,
        animation: &Gd<Animation>,
        track: i32,
        scale: f64,
    ) -> Result<Option<VarArray>, ScriptValueError> {
        let mut interpolation = match animation.track_get_interpolation_type(track) {
            InterpolationType::NEAREST => "step",
            InterpolationType::LINEAR | InterpolationType::LINEAR_ANGLE => "linear",
            _ => "spline",
        };
        if animation.value_track_get_update_mode(track) == UpdateMode::DISCRETE {
            interpolation = "step";
        }
        let mut keys = VarArray::new();
        for key in 0..animation.track_get_key_count(track) {
            let raw = animation.track_get_key_value(track, key);
            let converted = Self::convert_value(&raw, scale)?;
            if converted.is_empty() {
                let text = GString::from(&format!(
                    "track {}: unsupported value type {}",
                    animation.track_get_path(track),
                    raw.get_type().ord()
                ));
                SkExporter::push_warning(state, &text);
                return Ok(None);
            }
            let is_bool = converted.read_entry("kind")?.compare_text("bool")?;
            let step = if is_bool { "step" } else { interpolation };
            keys.push(&vdict! {
                "time" => animation.track_get_key_time(track, key),
                "value" => &converted,
                "interpolation" => step,
            });
        }
        Ok(Some(keys))
    }

    fn read_key_kind(key: &Variant) -> GString {
        key.to_script_dictionary()
            .ok()
            .and_then(|key| key.get("value"))
            .and_then(|value| value.to_script_dictionary().ok())
            .and_then(|value| value.get("kind"))
            .map_or_else(|| GString::from("number"), |kind| kind.stringify())
    }

    fn build_channel(
        state: &Rc<RefCell<ExporterState>>,
        animation: &Gd<Animation>,
        track: i32,
        mapped: &VarDictionary,
    ) -> Result<VarDictionary, ScriptValueError> {
        let track_type = animation.track_get_type(track);
        let scale = mapped.resolve_entry("scale", 1.0).to_script_float()?;
        let keys = match track_type {
            TrackType::BEZIER => Self::build_bezier_keys(animation, track, scale),
            TrackType::VALUE => {
                let Some(keys) = Self::build_value_keys(state, animation, track, scale)? else {
                    return Ok(VarDictionary::new());
                };
                keys
            }
            _ => {
                let text = GString::from(&format!(
                    "track {}: type {} is not exported (use value or bezier tracks)",
                    animation.track_get_path(track),
                    track_type.ord()
                ));
                SkExporter::push_warning(state, &text);
                return Ok(VarDictionary::new());
            }
        };
        if keys.is_empty() {
            return Ok(VarDictionary::new());
        }
        let kind = keys
            .get(keys.len() - 1)
            .map(|key| Self::read_key_kind(&key))
            .unwrap_or_else(|| GString::from("number"));
        Ok(vdict! {
            "property" => &mapped.read_entry("property")?,
            "valueKind" => &kind,
            "keyframes" => &keys,
        })
    }

    fn group_channel(
        grouped: &mut VarDictionary,
        order: &mut VarArray,
        target: &Variant,
        channel: &VarDictionary,
    ) -> Result<(), ScriptValueError> {
        if !grouped.contains_key(target) {
            grouped.set(target, &VarArray::new());
            order.push(target);
        }
        let mut channels = grouped.get(target).unwrap_or_default().to_script_array()?;
        channels.push(channel);
        Ok(())
    }

    fn collect_key_times(
        state: &Rc<RefCell<ExporterState>>,
        animation: &Gd<Animation>,
        tracks: &VarDictionary,
    ) -> Result<Option<Vec<f64>>, ScriptValueError> {
        let mut times: Vec<f64> = Vec::new();
        for (_, track) in tracks.iter_shared() {
            let track = track.to_script_int()? as i32;
            let track_type = animation.track_get_type(track);
            if track_type != TrackType::BEZIER && track_type != TrackType::VALUE {
                let text = GString::from(&format!(
                    "track {}: only bezier or float value tracks can drive a vec3 component",
                    animation.track_get_path(track)
                ));
                SkExporter::push_warning(state, &text);
                return Ok(None);
            }
            for key in 0..animation.track_get_key_count(track) {
                let time = animation.track_get_key_time(track, key);
                let is_known = times.iter().any(|existing| absf(existing - time) < 0.00001);
                if !is_known {
                    times.push(time);
                }
            }
        }
        times.sort_by(f64::total_cmp);
        Ok(Some(times))
    }

    fn detect_linear_tracks(
        animation: &Gd<Animation>,
        tracks: &VarDictionary,
    ) -> Result<bool, ScriptValueError> {
        for (_, track) in tracks.iter_shared() {
            let track = track.to_script_int()? as i32;
            let is_bezier = animation.track_get_type(track) == TrackType::BEZIER;
            let interpolation = animation.track_get_interpolation_type(track);
            if is_bezier || interpolation != InterpolationType::LINEAR {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn sample_component(
        animation: &Gd<Animation>,
        track: i32,
        at: i32,
        time: f64,
        component: &Variant,
        handles: &mut VarDictionary,
    ) -> Result<Variant, ScriptValueError> {
        if animation.track_get_type(track) != TrackType::BEZIER {
            let sampled = animation.value_track_interpolate(track, time);
            return Ok(sampled.to_script_float()?.to_variant());
        }
        if at < 0 {
            return Ok(f64::from(animation.bezier_track_interpolate(track, time)).to_variant());
        }
        let handle_in = animation.bezier_track_get_key_in_handle(track, at);
        let handle_out = animation.bezier_track_get_key_out_handle(track, at);
        handles.set(component, &varray![handle_in, handle_out]);
        Ok(f64::from(animation.bezier_track_get_key_value(track, at)).to_variant())
    }

    fn read_handle(pair: &Variant, side: usize) -> Result<Vector2, ScriptValueError> {
        let handle = pair.to_script_array()?.get(side).unwrap_or_default();
        handle
            .try_to::<Vector2>()
            .map_err(|_| ScriptValueError::Convert {
                expected: "Vector2",
                found: handle.get_type(),
            })
    }

    fn add_vec3_tangents(
        key: &mut VarDictionary,
        handles: &VarDictionary,
    ) -> Result<(), ScriptValueError> {
        let mut dt = [0.0_f64, 0.0_f64];
        let mut dv = [varray![0.0, 0.0, 0.0], varray![0.0, 0.0, 0.0]];
        for side in 0..2 {
            for (_, pair) in handles.iter_shared() {
                let handle = Self::read_handle(&pair, side)?;
                if is_zero_approx(dt[side]) && !is_zero_approx(f64::from(handle.x)) {
                    dt[side] = f64::from(handle.x);
                }
            }
            for (component, pair) in handles.iter_shared() {
                let handle = Self::read_handle(&pair, side)?;
                let handle_x = f64::from(handle.x);
                if !is_zero_approx(handle_x) && !is_zero_approx(dt[side]) {
                    let slope = f64::from(handle.y) * dt[side] / handle_x;
                    dv[side].set(component.to_script_int()? as usize, &slope.to_variant());
                }
            }
        }
        if is_zero_approx(dt[0]) && is_zero_approx(dt[1]) {
            return Ok(());
        }
        key.set("tangentMode", "custom");
        if !is_zero_approx(dt[0]) {
            key.set("tangentIn", &vdict! { "dt" => dt[0], "dv" => &dv[0] });
        }
        if !is_zero_approx(dt[1]) {
            key.set("tangentOut", &vdict! { "dt" => dt[1], "dv" => &dv[1] });
        }
        Ok(())
    }

    fn build_vec3_channel(
        state: &Rc<RefCell<ExporterState>>,
        animation: &Gd<Animation>,
        mapped: &VarDictionary,
        tracks: &VarDictionary,
    ) -> Result<VarDictionary, ScriptValueError> {
        let Some(times) = Self::collect_key_times(state, animation, tracks)? else {
            return Ok(VarDictionary::new());
        };
        let is_linear = Self::detect_linear_tracks(animation, tracks)?;
        let base = mapped
            .read_entry("base")?
            .try_to::<Vector3>()
            .map_err(|_| ScriptValueError::Convert {
                expected: "Vector3",
                found: VariantType::NIL,
            })?;
        let mut keys = VarArray::new();
        for time in times {
            let mut value = varray![f64::from(base.x), f64::from(base.y), f64::from(base.z)];
            let mut handles = VarDictionary::new();
            for (component, track) in tracks.iter_shared() {
                let track = track.to_script_int()? as i32;
                let index = component.to_script_int()?;
                let at = animation
                    .track_find_key_ex(track, time)
                    .find_mode(FindMode::APPROX)
                    .done();
                value.set(
                    index as usize,
                    &Self::sample_component(animation, track, at, time, &component, &mut handles)?,
                );
            }
            let interpolation = if is_linear { "linear" } else { "spline" };
            let mut key = vdict! {
                "time" => time,
                "value" => &vdict! { "kind" => "vec3", "value" => &value },
                "interpolation" => interpolation,
            };
            Self::add_vec3_tangents(&mut key, &handles)?;
            keys.push(&key);
        }
        Ok(vdict! {
            "property" => &mapped.read_entry("property")?,
            "valueKind" => "vec3",
            "keyframes" => &keys,
        })
    }

    fn build_timeline(
        state: &Rc<RefCell<ExporterState>>,
        base: Option<&Gd<Node>>,
        animation: &Gd<Animation>,
        id: &GString,
        clip_name: &GString,
    ) -> Result<VarDictionary, ScriptValueError> {
        let mut grouped = VarDictionary::new();
        let mut order = VarArray::new();
        let mut combos = VarDictionary::new();
        for track in 0..animation.get_track_count() {
            if !animation.track_is_enabled(track) {
                continue;
            }
            let mapped = Self::resolve_track_target(state, base, &animation.track_get_path(track))?;
            if mapped.is_empty() {
                continue;
            }
            if mapped.resolve_entry("combine", false).booleanize() {
                Self::add_combo_track(&mut combos, &mapped, track)?;
                continue;
            }
            let channel = Self::build_channel(state, animation, track, &mapped)?;
            if channel.is_empty() {
                continue;
            }
            let target = mapped.read_entry("target")?;
            Self::group_channel(&mut grouped, &mut order, &target, &channel)?;
        }
        for (_, combo) in combos.iter_shared() {
            let combo = combo.to_script_dictionary()?;
            let combo_mapped = combo.read_entry("mapped")?.to_script_dictionary()?;
            let tracks = combo.read_entry("tracks")?.to_script_dictionary()?;
            let merged = Self::build_vec3_channel(state, animation, &combo_mapped, &tracks)?;
            if merged.is_empty() {
                continue;
            }
            let target = combo_mapped.read_entry("target")?;
            Self::group_channel(&mut grouped, &mut order, &target, &merged)?;
        }
        let mut keyed = VarArray::new();
        for target in order.iter_shared() {
            let channels = grouped.read_entry(&target.stringify().to_string())?;
            keyed.push(&vdict! { "target" => &target, "channels" => &channels });
        }
        let loop_mode = match animation.get_loop_mode() {
            LoopMode::LINEAR => "loop",
            LoopMode::PINGPONG => "pingPong",
            _ => "oneShot",
        };
        let seed = format!("timeline/{id}");
        let uuid = SkExporter::call_util(state, "uuid_from", &[seed.to_variant()])?;
        Ok(vdict! {
            "id" => id,
            "uuid" => &uuid,
            "name" => clip_name,
            "fps" => 30,
            "duration" => animation.get_length(),
            "loopMode" => loop_mode,
            "keyedObjects" => &keyed,
        })
    }

    pub(crate) fn build_timelines(
        state: &Rc<RefCell<ExporterState>>,
        clip_ids: &mut VarDictionary,
        durations: &mut VarDictionary,
        player: Option<Gd<AnimationPlayer>>,
    ) -> Result<VarArray, ScriptValueError> {
        clip_ids.clear();
        durations.clear();
        let mut out = VarArray::new();
        let Some(player) = player else {
            return Ok(out);
        };
        let base = player
            .get_node_or_null(&player.get_root_node())
            .or_else(|| player.get_parent());
        let mut used = HashSet::new();
        for clip in player.get_animation_list().as_slice() {
            if *clip == "RESET" {
                continue;
            }
            let Some(animation) = player.get_animation(&StringName::from(clip)) else {
                continue;
            };
            let mut id = SkExporter::call_util(state, "id_safe", &[clip.to_variant()])?
                .stringify()
                .to_string();
            while used.contains(&id) {
                id.push('_');
            }
            used.insert(id.clone());
            let id = GString::from(&id);
            clip_ids.set(clip, &id);
            durations.set(&id, animation.get_length());
            out.push(&Self::build_timeline(
                state,
                base.as_ref(),
                &animation,
                &id,
                clip,
            )?);
        }
        Ok(out)
    }
}
