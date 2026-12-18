#![expect(
    clippy::disallowed_types,
    reason = "godot_api macro expansion emits sibling items referencing std::sync::Mutex"
)]

use crate::model::ExporterState;
use crate::object::SkExporter;
use crate::util::{
    add_combo_track, add_vec3_tangents, append_component, build_bezier_keys, build_mapping,
    call_sk_util, convert_value, detect_linear_tracks, group_channel, read_key_kind,
    resolve_block_target, resolve_material_node_property, sample_component, split_component,
};
use godot::builtin::{
    GString, NodePath, StringName, VarArray, VarDictionary, VariantType, Vector3, varray, vdict,
};
use godot::classes::animation::{FindMode, InterpolationType, LoopMode, TrackType, UpdateMode};
use godot::classes::{Animation, AnimationPlayer, Node, Object};
use godot::global::{absf, godot_error};
use godot::meta::ToGodot;
use godot::obj::{EngineEnum, Gd};
use godot::register::{GodotClass, godot_api};
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VarDictionaryExt, VariantExt};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted, rename = SKTimelines)]
pub struct SkTimelines {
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
            let node_property = resolve_material_node_property(material, &selector, inputs)?;
            let Some(node_property) = node_property else {
                return Ok(VarDictionary::new());
            };
            property = node_property;
        }
        let material_id = SkExporter::assign_material_id(state, Some(material));
        let mut out = build_mapping(&format!("/materialOverrides/{material_id}"), &property);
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
            let property = append_component(&subs[1..].join("/"), component);
            let snake = call_sk_util("snake_path", &[property.to_variant()])?;
            return Ok(vdict! { "target" => "/render_settings", "property" => &snake });
        }
        let content = state.borrow().content.clone();
        let Some(content) = content else {
            return Ok(VarDictionary::new());
        };
        let mut material = None;
        let mut rest = &subs[1..];
        if head == "materials" && subs.len() >= 3 {
            let selector = GString::from(subs[1].as_str());
            let materials = &content.materials;
            if selector.is_valid_int() {
                let index = selector.to_int();
                let is_inside = index >= 0 && (index as usize) < materials.len();
                if is_inside {
                    material = materials
                        .get(index as usize)
                        .flatten()
                        .map(Gd::upcast::<Object>);
                }
            }
            rest = &subs[2..];
        } else if head.starts_with("material_") || head.starts_with("material/") {
            let held = node.read_property(head);
            if held.is_sk_object("SKMaterial") {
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
        Ok(build_mapping(&format!("/node/{uid}"), &property))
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
            let property = append_component(&procedural, component);
            return Ok(build_mapping(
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
                resolve_block_target(node, &kind, &id, subs, component)
            }
            "light" => Ok(build_mapping(
                &format!("/lights/{id}"),
                &append_component(head, component),
            )),
            "camera" => {
                let is_fov = head == "fov";
                let property = if is_fov { "yfov" } else { head };
                let scale = if is_fov {
                    std::f64::consts::PI / 180.0
                } else {
                    1.0
                };
                let mut mapping = build_mapping(
                    &format!("/cameras/{id}"),
                    &append_component(property, component),
                );
                mapping.set("scale", scale);
                Ok(mapping)
            }
            "lsystem" => Ok(build_mapping(
                &format!("/generators/{id}"),
                &append_component(&joined, component),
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
        let component = split_component(&mut subs);
        let mapped = Self::resolve_property_target(state, &node, &subs, component)?;
        if mapped.is_empty() {
            let text = GString::from(&format!("track {path}: property is not exported"));
            SkExporter::push_warning(state, &text);
        }
        Ok(mapped)
    }

    fn build_value_keys(
        state: &Rc<RefCell<ExporterState>>,
        animation: &Gd<Animation>,
        track: i32,
        scale: f64,
    ) -> Result<Option<VarArray>, ScriptValueError> {
        let update_mode = animation.value_track_get_update_mode(track);
        let interpolation = if update_mode == UpdateMode::DISCRETE {
            "step"
        } else {
            match animation.track_get_interpolation_type(track) {
                InterpolationType::NEAREST => "step",
                InterpolationType::LINEAR | InterpolationType::LINEAR_ANGLE => "linear",
                _ => "spline",
            }
        };
        let mut keys = VarArray::new();
        for key in 0..animation.track_get_key_count(track) {
            let raw = animation.track_get_key_value(track, key);
            let converted = convert_value(&raw, scale)?;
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

    fn build_channel(
        state: &Rc<RefCell<ExporterState>>,
        animation: &Gd<Animation>,
        track: i32,
        mapped: &VarDictionary,
    ) -> Result<VarDictionary, ScriptValueError> {
        let track_type = animation.track_get_type(track);
        let scale = mapped.resolve_entry("scale", 1.0).to_script_float()?;
        let keys = match track_type {
            TrackType::BEZIER => build_bezier_keys(animation, track, scale),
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
            .map(|key| read_key_kind(&key))
            .unwrap_or_else(|| GString::from("number"));
        Ok(vdict! {
            "property" => &mapped.read_entry("property")?,
            "valueKind" => &kind,
            "keyframes" => &keys,
        })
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

    fn build_vec3_channel(
        state: &Rc<RefCell<ExporterState>>,
        animation: &Gd<Animation>,
        mapped: &VarDictionary,
        tracks: &VarDictionary,
    ) -> Result<VarDictionary, ScriptValueError> {
        let Some(times) = Self::collect_key_times(state, animation, tracks)? else {
            return Ok(VarDictionary::new());
        };
        let is_linear = detect_linear_tracks(animation, tracks)?;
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
                    &sample_component(animation, track, at, time, &component, &mut handles)?,
                );
            }
            let interpolation = if is_linear { "linear" } else { "spline" };
            let mut key = vdict! {
                "time" => time,
                "value" => &vdict! { "kind" => "vec3", "value" => &value },
                "interpolation" => interpolation,
            };
            add_vec3_tangents(&mut key, &handles)?;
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
                add_combo_track(&mut combos, &mapped, track)?;
                continue;
            }
            let channel = Self::build_channel(state, animation, track, &mapped)?;
            if channel.is_empty() {
                continue;
            }
            let target = mapped.read_entry("target")?;
            group_channel(&mut grouped, &mut order, &target, &channel)?;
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
            group_channel(&mut grouped, &mut order, &target, &merged)?;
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
        let uuid = call_sk_util("uuid_from", &[seed.to_variant()])?;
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
            let mut id = call_sk_util("id_safe", &[clip.to_variant()])?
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
