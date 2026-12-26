use crate::binding::util::build_bindings;
use crate::curl::util::{encode_baked_curl_paths, encode_curl_binary};
use crate::deformer::model::{BendStack, BendStep, DeformerParams};
use crate::deformer::util::build_deformer_frame;
use crate::lsystem::model::LSystem;
use crate::manifest::model::{BakedCurlPaths, Manifest, SceneDef};
use crate::math::model::{Mat4, Vec3};
use crate::noise::perlin::Perlin;
use crate::scene::model::{
    GeneratorOutput, ModuleOutput, NamedBinding, Prepared, PropertyRef, PropertyUpdate,
    PropertyValue, Scene, SceneError,
};
use crate::scene::util::{
    build_datablock_channels, build_dirty, build_empty_cloner_scratch, build_node_scales,
    evaluate_scene, evaluate_scene_generators, step_scene,
};
use crate::statemachine::model::{CurrentLayerState, LayerState, SceneEvent};
use crate::statemachine::util::{collect_layer_states, select_current_layer_states};
use crate::value::model::Value;
use std::collections::HashMap;
use std::ops::{Add as _, Sub as _};
use std::sync::Arc;
use std::time::Duration;

const STEPS_PER_SECOND: f64 = 60.0;
const NANOS_PER_SECOND: f64 = 1e9;
const STEP_HYSTERESIS: f64 = 0.5;
const STEP_FLOOR: f64 = 0.5;
const STEP_DURATION: Duration = Duration::from_nanos(16_666_667);

fn build_runtime_manifest(base: &Manifest) -> Manifest {
    Manifest {
        nodes: base.nodes.clone(),
        datablocks: Vec::new(),
        generators: base.generators.clone(),
        effectors: base.effectors.clone(),
        fields: base.fields.clone(),
        deformers: Vec::new(),
        timelines: Vec::new(),
        scene: SceneDef {
            state_machines: Vec::new(),
            environments: Vec::new(),
        },
        bindings: Vec::new(),
        events: Vec::new(),
        bindings_graph: None,
        lights: Vec::new(),
        cameras: Vec::new(),
        active_camera: None,
        render_settings: serde_json::Value::Null,
        textures: Vec::new(),
        baked_curl_paths: Vec::new(),
        baked_curl_path_uris: Vec::new(),
        baked_timelines_uri: None,
        images: Vec::new(),
    }
}

impl Scene {
    pub fn new(prepared: Arc<Prepared>, noise: Perlin) -> Self {
        Self::new_with_motion(prepared, noise, Vec::new())
    }

    pub fn new_with_motion(
        prepared: Arc<Prepared>,
        noise: Perlin,
        motion_datablocks: Vec<String>,
    ) -> Self {
        let base = &prepared.manifest;
        let bindings = build_bindings(&base.bindings);
        let mut datablock_scales = Vec::new();
        let channels = &prepared.channels;
        let datablock_channels = build_datablock_channels(base, channels, &mut datablock_scales);
        let node_scales = build_node_scales(base, &datablock_scales);
        let manifest = build_runtime_manifest(base);
        let mut scene = Self {
            doc: prepared.base_values.clone(),
            rest: prepared.base_values.clone(),
            values: Vec::new(),
            previous: Vec::new(),
            changed: Vec::new(),
            object_dirty: Vec::new(),
            dirty: build_dirty(&manifest),
            primed: false,
            machine: prepared.machine.clone(),
            graph: prepared.graph.clone(),
            events: prepared.events.clone(),
            prepared,
            manifest,
            bindings,
            noise,
            time: Duration::ZERO,
            pending_steps: 0.0,
            steps: 0,
            worlds: Vec::new(),
            node_visible: Vec::new(),
            generators: Vec::new(),
            cloner_scratch: build_empty_cloner_scratch(),
            curl_paths: HashMap::new(),
            motion_datablocks,
            is_motion_refresh: false,
            lsystems: HashMap::new(),
            datablock_channels,
            datablock_scales,
            node_scales,
        };
        step_scene(&mut scene, false, None);
        evaluate_scene(&mut scene);
        scene.rest.clone_from(&scene.doc);
        scene
    }

    pub fn from_prepared(prepared: Arc<Prepared>) -> Self {
        Self::new(prepared, Perlin::new(0))
    }

    pub fn with_noise(json: &str, noise: Perlin) -> Result<Self, SceneError> {
        Ok(Self::new(Arc::new(Prepared::from_json(json)?), noise))
    }

    pub fn from_json(json: &str) -> Result<Self, SceneError> {
        Self::with_noise(json, Perlin::new(0))
    }

    fn find_generator(&self, id: &str) -> Option<&GeneratorOutput> {
        self.generators.iter().find(|generator| generator.id == id)
    }

    pub fn update_motion_datablocks(&mut self, datablocks: Vec<String>) {
        self.motion_datablocks = datablocks;
        self.is_motion_refresh = true;
        let prepared = Arc::clone(&self.prepared);
        evaluate_scene_generators(self, &prepared, false);
        self.is_motion_refresh = false;
    }

    pub fn tick(&mut self, dt: Duration) {
        self.pending_steps += dt.as_nanos() as f64 * STEPS_PER_SECOND / NANOS_PER_SECOND;
        let count = self.pending_steps.add(STEP_HYSTERESIS).floor().max(0.0) as u64;
        self.pending_steps = self.pending_steps.sub(count as f64).max(-STEP_FLOOR);
        if count == 0 {
            step_scene(self, true, Some(Duration::ZERO));
        }
        for step_index in 0..count {
            step_scene(self, step_index + 1 == count, Some(STEP_DURATION));
        }
        self.steps += count;
        let elapsed_secs = self.steps as f64 / STEPS_PER_SECOND;
        self.time = Duration::try_from_secs_f64(elapsed_secs).unwrap_or(Duration::ZERO);
        evaluate_scene(self);
    }

    pub fn set_binding(&mut self, id: &str, value: Value) -> Result<(), SceneError> {
        self.bindings.queue(id, value)?;
        Ok(())
    }

    pub fn fire(&mut self, id: &str) -> Result<(), SceneError> {
        self.bindings.fire(id)?;
        Ok(())
    }

    pub fn find_binding(&self, id: &str) -> Option<Value> {
        self.bindings.find_current(id)
    }

    pub fn collect_bindings(&self) -> Vec<NamedBinding> {
        self.bindings
            .collect_all()
            .into_iter()
            .map(|entry| NamedBinding {
                id: entry.id,
                value: entry.value,
            })
            .collect()
    }

    pub fn take_events(&mut self) -> Vec<SceneEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn collect_layer_states(&self) -> Vec<LayerState> {
        collect_layer_states(&self.machine)
    }

    pub fn select_current_layer_states(&self) -> impl Iterator<Item = CurrentLayerState<'_>> {
        select_current_layer_states(&self.machine)
    }

    pub fn select_property_refs(&self) -> impl Iterator<Item = PropertyRef<'_>> {
        self.prepared.plan.properties.iter().filter_map(|property| {
            Some(PropertyRef {
                channel: property.channel,
                pointer: &property.pointer,
                value: self.values[property.channel].as_ref()?,
            })
        })
    }

    pub fn select_changed_properties(&self) -> impl Iterator<Item = PropertyUpdate<'_>> {
        let properties = self.prepared.plan.properties.iter().enumerate();
        properties
            .filter(|(_, property)| self.changed[property.channel])
            .filter_map(|(index, property)| {
                Some(PropertyUpdate {
                    index,
                    value: self.values[property.channel].as_ref()?,
                })
            })
    }

    pub fn select_all_properties(&self) -> impl Iterator<Item = PropertyUpdate<'_>> {
        self.prepared
            .plan
            .properties
            .iter()
            .enumerate()
            .filter_map(|(index, property)| {
                Some(PropertyUpdate {
                    index,
                    value: self.values[property.channel].as_ref()?,
                })
            })
    }

    pub fn collect_properties(&self) -> Vec<PropertyValue> {
        self.select_property_refs()
            .map(|property| PropertyValue {
                channel: property.channel,
                pointer: property.pointer.to_string(),
                value: property.value.clone(),
            })
            .collect()
    }

    pub fn find_module_scale(&self, module: &ModuleOutput) -> Option<Vec3> {
        Some(self.datablock_scales[module.scale_slot?].scale)
    }

    pub fn find_node_scale(&self, node: usize) -> Option<Vec3> {
        let slot = self.node_scales.get(node).copied().flatten()?;
        Some(self.datablock_scales[slot].scale)
    }

    pub fn select_deformed_node_uids(&self) -> impl Iterator<Item = &str> {
        let nodes = &self.manifest.nodes;
        let links = &self.prepared.plan.deformers;
        let mut previous = None;
        links
            .iter()
            .map(move |link| nodes[link.mesh].uid.as_str())
            .filter(move |&uid| previous.replace(uid) != Some(uid))
    }

    pub fn collect_deformed_nodes(&self) -> Vec<String> {
        self.select_deformed_node_uids()
            .map(str::to_string)
            .collect()
    }

    pub fn build_deform_stack(&self, node_uid: &str) -> BendStack {
        let mut steps = Vec::new();
        let Some(&mesh) = self.prepared.index.nodes.get(node_uid) else {
            return BendStack { steps };
        };
        for link in self
            .prepared
            .plan
            .deformers
            .iter()
            .filter(|link| link.mesh == mesh)
        {
            let node = &self.manifest.nodes[link.node];
            let Some(def) = node.deformer.as_deref().and_then(|id| {
                self.prepared
                    .manifest
                    .deformers
                    .iter()
                    .find(|deformer| deformer.id == id)
            }) else {
                continue;
            };
            let DeformerParams::Bend(bend) = &def.params else {
                continue;
            };
            steps.push(BendStep {
                frame: build_deformer_frame(node),
                bend: bend.clone(),
            });
        }
        BendStack { steps }
    }

    pub fn deform_mesh(&self, node_uid: &str, positions: &mut [f32], normals: &mut [f32]) {
        self.build_deform_stack(node_uid).apply(positions, normals);
    }

    pub fn write_deformer_signature(&self, node_uid: &str, out: &mut Vec<f32>) {
        out.clear();
        let Some(&mesh) = self.prepared.index.nodes.get(node_uid) else {
            return;
        };
        for link in self
            .prepared
            .plan
            .deformers
            .iter()
            .filter(|link| link.mesh == mesh)
        {
            let node = &self.manifest.nodes[link.node];
            out.extend(node.translation);
            out.extend(node.rotation);
            out.extend(node.scale);
            if let Some(DeformerParams::Bend(bend)) = node
                .deformer
                .as_deref()
                .and_then(|id| {
                    self.prepared
                        .manifest
                        .deformers
                        .iter()
                        .find(|deformer| deformer.id == id)
                })
                .map(|deformer| &deformer.params)
            {
                out.extend(bend.size);
                out.extend([
                    bend.strength,
                    bend.angle,
                    f32::from(u8::from(bend.keep_length)),
                ]);
            }
        }
    }

    pub fn compute_deformer_signature(&self, node_uid: &str) -> Vec<f32> {
        let mut out = Vec::new();
        self.write_deformer_signature(node_uid, &mut out);
        out
    }

    pub fn time(&self) -> Duration {
        self.time
    }

    pub fn collect_baked_curl_paths(&self) -> Vec<BakedCurlPaths> {
        let mut keys: Vec<_> = self.curl_paths.keys().copied().collect();
        keys.sort_by_key(|key| (key.node, key.slot));
        keys.iter()
            .filter_map(|key| {
                let built = self.curl_paths[key].curl.paths.as_ref()?;
                let node = &self.manifest.nodes.get(key.node)?.uid;
                encode_baked_curl_paths(node, key.slot, built)
            })
            .collect()
    }

    pub fn collect_baked_curl_binaries(&self) -> Vec<Vec<u8>> {
        let mut keys: Vec<_> = self.curl_paths.keys().copied().collect();
        keys.sort_by_key(|key| (key.node, key.slot));
        keys.iter()
            .filter_map(|key| {
                let built = self.curl_paths[key].curl.paths.as_ref()?;
                let node = &self.manifest.nodes.get(key.node)?.uid;
                encode_curl_binary(node, key.slot, built)
            })
            .collect()
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn find_parent(&self, node: usize) -> Option<usize> {
        self.prepared.index.parents.get(node).copied().flatten()
    }

    pub fn node_worlds(&self) -> &[Mat4] {
        &self.worlds
    }

    pub fn node_visible(&self) -> &[u8] {
        &self.node_visible
    }

    pub fn generators(&self) -> &[GeneratorOutput] {
        &self.generators
    }

    pub fn select_lsystem_outputs(&self) -> &[GeneratorOutput] {
        self.generators
            .get(..self.prepared.plan.lsystem_count)
            .unwrap_or_default()
    }

    pub fn count_instances(&self, generator_id: &str) -> usize {
        self.find_generator(generator_id).map_or(0, |generator| {
            generator
                .modules
                .iter()
                .map(|module| module.transforms.len())
                .sum()
        })
    }

    pub fn collect_instances(&self, generator_id: &str) -> Vec<[f32; 16]> {
        self.find_generator(generator_id)
            .map(|generator| {
                generator
                    .modules
                    .iter()
                    .flat_map(|module| module.transforms.iter().copied())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn find_lsystem(&self, id: &str) -> Option<&LSystem> {
        self.lsystems.get(id)
    }
}
