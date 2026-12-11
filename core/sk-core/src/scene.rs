use std::collections::HashMap;
use std::sync::Arc;

use crate::bindings::Bindings;
use crate::cloner;
use crate::deformer::{BendStack, BendStep, DeformerParams, Frame};
use crate::effector::{self, EffectorCache};
use crate::graph::{Graph, Inputs};
use crate::motion::{self, ModuleMotion, MotionInput, MotionProgram, MotionState};
use crate::manifest::{ClonerDef, Distribution, Drive, Effector, EffectorParams, Field, Manifest, Node, ParsedManifest, Procedural, Shape};
use crate::math::{Mat4, Quat, Vec3};
use crate::noise::Perlin;
use crate::statemachine::{CurrentLayerState, Machine, SceneEvent};
use crate::timeline::{self, Channels, RawSections};
use crate::value::Value;

const STEPS_PER_SECOND: f64 = 60.0;
const STEP_NS: f64 = 1e9 / STEPS_PER_SECOND;
const STEP_MS: f64 = 1000.0 / STEPS_PER_SECOND;
const CLONE_COLOR: [f32; 4] = [1.0; 4];

pub struct Prepared {
    manifest: Manifest,
    channels: Channels,
    base_values: Vec<Option<Value>>,
    machine: Machine,
    graph: Graph,
    events: Vec<SceneEvent>,
    index: Index,
    plan: Plan,
}

impl Prepared {
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let ParsedManifest { manifest, sections } = Manifest::parse(json)?;
        let mut channels = Channels::default();
        let mut events = Vec::new();
        let machine = Machine::new(&manifest, &mut channels, &mut events);
        let graph = Graph::new(manifest.bindings_graph.as_ref(), &mut channels);
        let raw = RawSections::from_spans(&sections, &channels)?;
        let base_values = channels.keys.iter().map(|(target, path)| timeline::base_value(&manifest, &raw, target, path)).collect();
        let index = Index::build(&manifest);
        let plan = Plan::build(&manifest, &index, &channels);
        Ok(Self { manifest, channels, base_values, machine, graph, events, index, plan })
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn select_motion_datablocks(&self) -> Vec<String> {
        let mut datablocks: Vec<String> = self.plan.generators.iter().filter_map(|generator| generator.motion.as_ref()).flat_map(|program| program.datablocks.iter().cloned()).collect();
        datablocks.sort_unstable();
        datablocks.dedup();
        datablocks
    }

    pub fn select_property_pointers(&self) -> impl Iterator<Item = &str> {
        self.plan.properties.iter().map(|property| property.pointer.as_str())
    }
}

struct Plan {
    objects: Vec<AnimatedObject>,
    channel_objects: Vec<Option<usize>>,
    properties: Vec<PropertyChannel>,
    generators: Vec<GeneratorPlan>,
    lsystem_count: usize,
    deformers: Vec<DeformerLink>,
}

impl Plan {
    fn build(manifest: &Manifest, index: &Index, channels: &Channels) -> Self {
        let objects = build_animated_objects(manifest, index, channels);
        let generators = build_generator_plans(manifest, index, channels);
        Self {
            channel_objects: build_channel_objects(&objects, channels.len()),
            objects,
            properties: build_property_channels(channels),
            lsystem_count: generators.iter().filter(|generator| matches!(generator.kind, GeneratorKind::Lsystem)).count(),
            generators,
            deformers: build_deformer_links(manifest, index),
        }
    }
}

#[derive(Clone, Copy)]
enum ObjectKind {
    Node,
    Effector,
    Field,
    Generator,
}

struct AnimatedObject {
    kind: ObjectKind,
    targets: Vec<usize>,
    channels: Vec<usize>,
}

struct PropertyChannel {
    channel: usize,
    pointer: String,
}

#[derive(Clone, Copy)]
enum GeneratorKind {
    Lsystem,
    Cloner,
}

struct GeneratorPlan {
    kind: GeneratorKind,
    generator: usize,
    node: usize,
    always: bool,
    effectors: Vec<usize>,
    fields: Vec<usize>,
    nodes: Vec<usize>,
    motion: Option<MotionProgram>,
}

impl GeneratorPlan {
    fn is_stale(&self, dirty: &Dirty) -> bool {
        self.always
            || dirty.generators[self.generator]
            || self.effectors.iter().any(|&effector| dirty.effectors[effector])
            || self.fields.iter().any(|&field| dirty.fields[field])
            || self.nodes.iter().any(|&node| dirty.locals[node])
    }
}

struct DeformerLink {
    mesh: usize,
    node: usize,
}

#[derive(Clone, Default)]
struct Dirty {
    nodes: bool,
    effectors: Vec<bool>,
    fields: Vec<bool>,
    generators: Vec<bool>,
    locals: Vec<bool>,
}

impl Dirty {
    fn new(manifest: &Manifest) -> Self {
        Self {
            nodes: false,
            effectors: vec![false; manifest.effectors.len()],
            fields: vec![false; manifest.fields.len()],
            generators: vec![false; manifest.generators.len()],
            locals: vec![false; manifest.nodes.len()],
        }
    }

    fn clear(&mut self) {
        self.nodes = false;
        self.effectors.fill(false);
        self.fields.fill(false);
        self.generators.fill(false);
        self.locals.fill(false);
    }
}

#[derive(Clone)]
pub struct Scene {
    prepared: Arc<Prepared>,
    manifest: Manifest,
    doc: Vec<Option<Value>>,
    rest: Vec<Option<Value>>,
    values: Vec<Option<Value>>,
    previous: Vec<Option<Value>>,
    changed: Vec<bool>,
    object_dirty: Vec<bool>,
    dirty: Dirty,
    primed: bool,
    machine: Machine,
    graph: Graph,
    bindings: Bindings,
    events: Vec<SceneEvent>,
    noise: Perlin,
    time: f64,
    pending_ns: f64,
    steps: u64,
    worlds: Vec<Mat4>,
    node_visible: Vec<u8>,
    generators: Vec<GeneratorOutput>,
    cloner_scratch: ClonerScratch,
    curl_paths: HashMap<(usize, usize), EffectorCache>,
    motion_datablocks: Vec<String>,
    is_motion_refresh: bool,
    lsystems: HashMap<String, crate::lsystem::LSystem>,
    datablock_channels: Vec<DatablockChannel>,
    datablock_scales: Vec<DatablockScale>,
    node_scales: Vec<Option<usize>>,
}

#[derive(Clone)]
struct DatablockScale {
    datablock: String,
    scale: Vec3,
}

fn positions_of<T>(items: &[T], matches: impl Fn(&T) -> bool) -> Vec<usize> {
    items.iter().enumerate().filter(|(_, item)| matches(item)).map(|(position, _)| position).collect()
}

fn build_animated_objects(manifest: &Manifest, index: &Index, channels: &Channels) -> Vec<AnimatedObject> {
    let mut objects: Vec<AnimatedObject> = Vec::new();
    let mut lookup: HashMap<&str, usize> = HashMap::new();
    for (channel, (target, _)) in channels.keys.iter().enumerate() {
        let address = target.trim_start_matches('/');
        let Some((kind, id)) = address.split_once('/') else { continue };
        let (object_kind, targets) = match kind {
            "node" => (ObjectKind::Node, index.nodes.get(id).copied().into_iter().collect::<Vec<usize>>()),
            "effectors" => (ObjectKind::Effector, positions_of(&manifest.effectors, |effector| effector.id == id)),
            "fields" => (ObjectKind::Field, positions_of(&manifest.fields, |field| field.id == id)),
            "generators" => (ObjectKind::Generator, positions_of(&manifest.generators, |generator| generator.id == id)),
            _ => continue,
        };
        let slot = *lookup.entry(address).or_insert_with(|| {
            objects.push(AnimatedObject { kind: object_kind, targets, channels: Vec::new() });
            objects.len() - 1
        });
        objects[slot].channels.push(channel);
    }
    objects
}

fn build_channel_objects(objects: &[AnimatedObject], channel_count: usize) -> Vec<Option<usize>> {
    let mut channel_objects = vec![None; channel_count];
    for (slot, object) in objects.iter().enumerate() {
        for &channel in &object.channels {
            channel_objects[channel] = Some(slot);
        }
    }
    channel_objects
}

fn build_property_channels(channels: &Channels) -> Vec<PropertyChannel> {
    (0..channels.len())
        .filter(|&channel| !channels.keys[channel].0.starts_with("/node/"))
        .map(|channel| PropertyChannel { channel, pointer: channels.pointer(channel) })
        .collect()
}

fn build_generator_plans(manifest: &Manifest, index: &Index, channels: &Channels) -> Vec<GeneratorPlan> {
    let node_of = |id: &str| manifest.nodes.iter().position(|node| node.generator.as_deref() == Some(id));
    let mut plans = Vec::new();
    for (position, def) in manifest.generators.iter().enumerate().filter(|(_, def)| def.kind == "lsystem") {
        let Some(node) = node_of(&def.id) else { continue };
        plans.push(GeneratorPlan {
            kind: GeneratorKind::Lsystem,
            generator: position,
            node,
            always: def.lsystem.pulse.is_some(),
            effectors: Vec::new(),
            fields: Vec::new(),
            nodes: Vec::new(),
            motion: None,
        });
    }
    for (position, def) in manifest.generators.iter().enumerate() {
        let Some(cloner) = &def.cloner else { continue };
        let Some(node) = node_of(&def.id) else { continue };
        let motion = motion::build_program(manifest, index, channels, &def.id, cloner);
        plans.push(GeneratorPlan { motion, ..build_cloner_plan(manifest, index, position, node, cloner) });
    }
    plans
}

fn build_cloner_plan(manifest: &Manifest, index: &Index, position: usize, node: usize, cloner: &ClonerDef) -> GeneratorPlan {
    let mut always = matches!(cloner.distribution, Distribution::Modules(_));
    let mut effectors = Vec::new();
    let mut fields = Vec::new();
    let mut nodes = ancestors(index, node);
    for reference in cloner.effectors.iter().filter(|reference| reference.enabled) {
        let Some(effector_node) = index.nodes.get(&reference.node).copied() else { continue };
        nodes.extend(ancestors(index, effector_node));
        let Some(effector_index) = manifest.nodes[effector_node].effector.as_deref().and_then(|id| index.effectors.get(id).copied()) else {
            continue;
        };
        effectors.push(effector_index);
        let effector = &manifest.effectors[effector_index];
        let target = match &effector.params {
            EffectorParams::Curl(_) => {
                always = true;
                None
            }
            EffectorParams::Attract(attract) => attract.target.as_deref(),
            EffectorParams::PushApart(push) => push.target.as_deref(),
            _ => None,
        };
        if let Some(target_node) = target.and_then(|uid| index.nodes.get(uid).copied()) {
            nodes.extend(ancestors(index, target_node));
        }
        for field_ref in effector.fields.iter().filter(|field_ref| field_ref.enabled) {
            let Some(field_node) = index.nodes.get(&field_ref.node).copied() else { continue };
            nodes.extend(ancestors(index, field_node));
            let Some(field_index) = manifest.nodes[field_node].field.as_deref().and_then(|id| index.fields.get(id).copied()) else { continue };
            fields.push(field_index);
            if matches!(&manifest.fields[field_index].shape, Shape::Random(random) if random.drive == Drive::Auto) {
                always = true;
            }
        }
    }
    for source in cloner.sources.iter().filter_map(|uid| index.nodes.get(uid).copied()) {
        nodes.extend(ancestors(index, source));
        nodes.extend(collect_descendants(manifest, source));
    }
    for list in [&mut effectors, &mut fields, &mut nodes] {
        list.sort_unstable();
        list.dedup();
    }
    GeneratorPlan { kind: GeneratorKind::Cloner, generator: position, node, always, effectors, fields, nodes, motion: None }
}

fn build_deformer_links(manifest: &Manifest, index: &Index) -> Vec<DeformerLink> {
    let nodes = &manifest.nodes;
    let mut links: Vec<DeformerLink> = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node.deformer.as_deref().is_some_and(|id| manifest.deformers.iter().any(|d| d.id == id && d.enabled)))
        .filter_map(|(node, _)| {
            let mesh = index.parents[node]?;
            nodes[mesh].datablock.is_some().then_some(DeformerLink { mesh, node })
        })
        .collect();
    links.sort_unstable_by_key(|link| (link.mesh, link.node));
    links
}

#[derive(Debug, Clone)]
pub struct PropertyValue {
    pub channel: usize,
    pub pointer: String,
    pub value: Value,
}

pub struct PropertyRef<'a> {
    pub channel: usize,
    pub pointer: &'a str,
    pub value: &'a Value,
}

pub struct PropertyUpdate<'a> {
    pub index: usize,
    pub value: &'a Value,
}

#[derive(Clone)]
struct DatablockChannel {
    channel: usize,
    datablock: usize,
    scale: usize,
}

#[derive(Debug, Clone, Default)]
pub struct GeneratorOutput {
    pub id: String,
    pub node: String,
    pub modules: Vec<ModuleOutput>,
    pub revision: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ModuleOutput {
    pub symbol: String,
    pub datablock: String,
    pub transforms: Vec<[f32; 16]>,
    pub motion: Option<ModuleMotion>,
    pub(crate) scale_slot: Option<usize>,
}

impl ModuleOutput {
    pub fn select_colors(&self) -> impl ExactSizeIterator<Item = [f32; 4]> {
        std::iter::repeat_n(CLONE_COLOR, self.transforms.len())
    }
}

#[derive(Clone, Default)]
struct ClonerScratch {
    layout: Vec<(Vec3, Quat, Vec3)>,
    instances: Vec<Instance>,
    selection: Vec<usize>,
    motion: HashMap<usize, MotionState>,
}

struct ClonerTarget<'a> {
    node: usize,
    motion: Option<&'a MotionProgram>,
}

pub(crate) struct Context<'a> {
    pub manifest: &'a Manifest,
    pub index: &'a Index,
    pub worlds: &'a [Mat4],
    pub noise: &'a Perlin,
    pub time: f64,
}

impl<'a> Context<'a> {
    pub fn node_index(&self, uid: &str) -> Option<usize> {
        self.index.nodes.get(uid).copied()
    }

    pub fn field(&self, id: &str) -> Option<&'a Field> {
        self.index.fields.get(id).map(|&i| &self.manifest.fields[i])
    }

    fn effector(&self, id: &str) -> Option<&'a Effector> {
        self.index.effectors.get(id).map(|&i| &self.manifest.effectors[i])
    }
}

#[derive(Default)]
pub(crate) struct Index {
    pub nodes: HashMap<String, usize>,
    pub effectors: HashMap<String, usize>,
    fields: HashMap<String, usize>,
    parents: Vec<Option<usize>>,
}

#[derive(Debug, Clone)]
pub(crate) struct Instance {
    pub index: usize,
    pub euler: Vec3,
    pub rest: Vec3,
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Scene {
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        Self::with_noise(json, Perlin::default())
    }

    pub fn with_noise(json: &str, noise: Perlin) -> Result<Self, serde_json::Error> {
        Ok(Self::new(Arc::new(Prepared::from_json(json)?), noise))
    }

    pub fn from_prepared(prepared: Arc<Prepared>) -> Self {
        Self::new(prepared, Perlin::default())
    }

    pub fn new(prepared: Arc<Prepared>, noise: Perlin) -> Self {
        let base = &prepared.manifest;
        let bindings = Bindings::new(&base.bindings);
        let mut datablock_scales = Vec::new();
        let datablock_channels = build_datablock_channels(base, &prepared.channels, &mut datablock_scales);
        let node_scales = build_node_scales(base, &datablock_scales);
        let manifest = Manifest {
            nodes: base.nodes.clone(),
            generators: base.generators.clone(),
            effectors: base.effectors.clone(),
            fields: base.fields.clone(),
            ..Manifest::default()
        };
        let mut scene = Self {
            doc: prepared.base_values.clone(),
            rest: prepared.base_values.clone(),
            values: Vec::new(),
            previous: Vec::new(),
            changed: Vec::new(),
            object_dirty: Vec::new(),
            dirty: Dirty::new(&manifest),
            primed: false,
            machine: prepared.machine.clone(),
            graph: prepared.graph.clone(),
            events: prepared.events.clone(),
            prepared,
            manifest,
            bindings,
            noise,
            time: 0.0,
            pending_ns: 0.0,
            steps: 0,
            worlds: Vec::new(),
            node_visible: Vec::new(),
            generators: Vec::new(),
            cloner_scratch: ClonerScratch::default(),
            curl_paths: HashMap::new(),
            motion_datablocks: Vec::new(),
            is_motion_refresh: false,
            lsystems: HashMap::new(),
            datablock_channels,
            datablock_scales,
            node_scales,
        };
        scene.step(false, None);
        scene.evaluate();
        scene.rest.clone_from(&scene.doc);
        scene
    }

    pub fn update_motion_datablocks(&mut self, datablocks: Vec<String>) {
        self.motion_datablocks = datablocks;
        self.is_motion_refresh = true;
        let prepared = Arc::clone(&self.prepared);
        self.evaluate_generators(&prepared, false);
        self.is_motion_refresh = false;
    }

    pub fn tick(&mut self, dt_seconds: f32) {
        self.tick_ms(dt_seconds * 1000.0);
    }

    pub fn tick_ms(&mut self, dt_ms: f32) {
        self.pending_ns += (dt_ms.max(0.0) as f64 * 1_000_000.0).trunc();
        let count = (self.pending_ns / STEP_NS + 0.01).floor().max(0.0) as u64;
        self.pending_ns = (self.pending_ns - count as f64 * STEP_NS).max(-0.005 * STEP_NS);
        if count == 0 {
            self.step(true, Some(0.0));
        }
        for i in 0..count {
            self.step(i + 1 == count, Some(STEP_MS));
        }
        self.steps += count;
        self.time = self.steps as f64 / STEPS_PER_SECOND;
        self.evaluate();
    }

    pub fn set_binding(&mut self, id: &str, value: Value) -> Result<(), String> {
        self.bindings.queue(id, value)
    }

    pub fn fire(&mut self, id: &str) -> Result<(), String> {
        self.bindings.fire(id)
    }

    pub fn binding(&self, id: &str) -> Option<Value> {
        self.bindings.current(id)
    }

    pub fn bindings(&self) -> Vec<(String, Value)> {
        self.bindings.all()
    }

    pub fn take_events(&mut self) -> Vec<SceneEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn layer_states(&self) -> Vec<(String, String)> {
        self.machine.states()
    }

    pub fn current_layer_states(&self) -> impl Iterator<Item = CurrentLayerState<'_>> {
        self.machine.current_states()
    }

    pub fn property_refs(&self) -> impl Iterator<Item = PropertyRef<'_>> {
        self.prepared.plan.properties.iter().filter_map(|property| {
            Some(PropertyRef { channel: property.channel, pointer: &property.pointer, value: self.values[property.channel].as_ref()? })
        })
    }

    pub fn select_changed_properties(&self) -> impl Iterator<Item = PropertyUpdate<'_>> {
        let properties = self.prepared.plan.properties.iter().enumerate();
        properties.filter(|(_, property)| self.changed[property.channel]).filter_map(|(index, property)| {
            Some(PropertyUpdate { index, value: self.values[property.channel].as_ref()? })
        })
    }

    pub fn properties(&self) -> Vec<PropertyValue> {
        self.property_refs()
            .map(|property| PropertyValue { channel: property.channel, pointer: property.pointer.to_string(), value: property.value.clone() })
            .collect()
    }

    pub fn find_module_scale(&self, module: &ModuleOutput) -> Option<Vec3> {
        Some(self.datablock_scales[module.scale_slot?].scale)
    }

    pub fn find_node_scale(&self, node: usize) -> Option<Vec3> {
        let slot = self.node_scales.get(node).copied().flatten()?;
        Some(self.datablock_scales[slot].scale)
    }

    pub fn deformed_node_uids(&self) -> impl Iterator<Item = &str> {
        let nodes = &self.manifest.nodes;
        let links = &self.prepared.plan.deformers;
        let mut previous = None;
        links.iter().map(move |link| nodes[link.mesh].uid.as_str()).filter(move |&uid| previous.replace(uid) != Some(uid))
    }

    pub fn deformed_nodes(&self) -> Vec<String> {
        self.deformed_node_uids().map(str::to_string).collect()
    }

    pub fn deform_mesh(&self, node_uid: &str, positions: &mut [f32], normals: &mut [f32]) {
        self.build_deform_stack(node_uid).apply(positions, normals);
    }

    pub fn build_deform_stack(&self, node_uid: &str) -> BendStack {
        let mut steps = Vec::new();
        if let Some(&mesh) = self.prepared.index.nodes.get(node_uid) {
            for link in self.prepared.plan.deformers.iter().filter(|link| link.mesh == mesh) {
                let node = &self.manifest.nodes[link.node];
                let Some(def) = node.deformer.as_deref().and_then(|id| self.prepared.manifest.deformers.iter().find(|d| d.id == id)) else {
                    continue;
                };
                let DeformerParams::Bend(bend) = &def.params else { continue };
                steps.push(BendStep { frame: Frame::of(node), bend: bend.clone() });
            }
        }
        BendStack { steps }
    }

    pub fn deformer_signature(&self, node_uid: &str) -> Vec<f32> {
        let mut out = Vec::new();
        self.write_deformer_signature(node_uid, &mut out);
        out
    }

    pub fn write_deformer_signature(&self, node_uid: &str, out: &mut Vec<f32>) {
        out.clear();
        let Some(&mesh) = self.prepared.index.nodes.get(node_uid) else { return };
        for link in self.prepared.plan.deformers.iter().filter(|link| link.mesh == mesh) {
            let node = &self.manifest.nodes[link.node];
            out.extend(node.translation);
            out.extend(node.rotation);
            out.extend(node.scale);
            if let Some(DeformerParams::Bend(bend)) =
                node.deformer.as_deref().and_then(|id| self.prepared.manifest.deformers.iter().find(|d| d.id == id)).map(|d| &d.params)
            {
                out.extend(bend.size);
                out.extend([bend.strength, bend.angle, f32::from(u8::from(bend.keep_length))]);
            }
        }
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn parent_of(&self, node: usize) -> Option<usize> {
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
        self.generators.get(..self.prepared.plan.lsystem_count).unwrap_or_default()
    }

    pub fn instance_count(&self, generator_id: &str) -> usize {
        self.generator(generator_id).map_or(0, |g| g.modules.iter().map(|m| m.transforms.len()).sum())
    }

    pub fn instances(&self, generator_id: &str) -> Vec<[f32; 16]> {
        self.generator(generator_id)
            .map(|g| g.modules.iter().flat_map(|m| m.transforms.iter().copied()).collect())
            .unwrap_or_default()
    }

    pub fn lsystem(&self, id: &str) -> Option<&crate::lsystem::LSystem> {
        self.lsystems.get(id)
    }

    fn generator(&self, id: &str) -> Option<&GeneratorOutput> {
        self.generators.iter().find(|g| g.id == id)
    }

    fn step(&mut self, apply_inputs: bool, machine_dt_ms: Option<f64>) {
        let dt_ms = machine_dt_ms.unwrap_or(0.0);
        self.bindings.begin_step(apply_inputs);
        if !self.graph.is_empty() {
            let mut io = Inputs { bindings: &mut self.bindings, dt_ms, values: &self.doc, base: &self.prepared.base_values };
            self.graph.pre(&mut io);
        }
        if machine_dt_ms.is_some() {
            self.machine.step(dt_ms, &mut self.bindings, &mut self.events);
        }
        self.bindings.end_step();
    }

    fn evaluate(&mut self) {
        let prepared = Arc::clone(&self.prepared);
        let first = !self.primed;
        for (ch, v) in self.machine.take_resets() {
            self.rest[ch] = Some(v);
        }
        self.doc.clone_from(&self.rest);
        self.machine.pose(&self.bindings, &mut self.doc);
        std::mem::swap(&mut self.values, &mut self.previous);
        self.values.clone_from(&self.doc);
        if !self.graph.is_empty() {
            let mut io = Inputs { bindings: &mut self.bindings, dt_ms: 0.0, values: &self.doc, base: &prepared.base_values };
            for (ch, v) in self.graph.post(&mut io) {
                self.values[ch] = Some(v);
            }
        }
        self.detect_changes(&prepared.plan, first);
        self.apply_changes(&prepared);
        if first || self.dirty.nodes {
            self.worlds = node_worlds(&self.manifest, &prepared.index);
            self.node_visible = compute_node_visibility(&self.manifest, &prepared.index);
        }
        if first || self.datablock_channels.iter().any(|link| self.changed[link.channel]) {
            self.update_datablock_scales();
        }
        self.evaluate_generators(&prepared, first);
        self.primed = true;
    }

    fn detect_changes(&mut self, plan: &Plan, first: bool) {
        self.changed.clear();
        if first {
            self.changed.resize(self.values.len(), true);
        } else {
            self.changed.extend(self.values.iter().zip(&self.previous).map(|(now, before)| now != before));
        }
        self.object_dirty.clear();
        self.object_dirty.resize(plan.objects.len(), false);
        for (channel, &changed) in self.changed.iter().enumerate() {
            if changed && let Some(object) = plan.channel_objects[channel] {
                self.object_dirty[object] = true;
            }
        }
    }

    fn apply_changes(&mut self, prepared: &Prepared) {
        self.dirty.clear();
        let base = &prepared.manifest;
        let mut euler = HashMap::new();
        for (slot, object) in prepared.plan.objects.iter().enumerate() {
            if !self.object_dirty[slot] {
                continue;
            }
            match object.kind {
                ObjectKind::Node => {
                    self.dirty.nodes = true;
                    for &i in &object.targets {
                        let source = &base.nodes[i];
                        let node = &mut self.manifest.nodes[i];
                        node.translation = source.translation;
                        node.rotation = source.rotation;
                        node.scale = source.scale;
                        node.visible = source.visible;
                        self.dirty.locals[i] = true;
                    }
                }
                ObjectKind::Effector => {
                    for &i in &object.targets {
                        self.manifest.effectors[i].clone_from(&base.effectors[i]);
                        self.dirty.effectors[i] = true;
                    }
                }
                ObjectKind::Field => {
                    for &i in &object.targets {
                        self.manifest.fields[i].clone_from(&base.fields[i]);
                        self.dirty.fields[i] = true;
                    }
                }
                ObjectKind::Generator => {
                    for &i in &object.targets {
                        self.manifest.generators[i].clone_from(&base.generators[i]);
                        self.dirty.generators[i] = true;
                    }
                }
            }
            for &channel in &object.channels {
                if let Some(value) = &self.values[channel] {
                    let (target, path) = &prepared.channels.keys[channel];
                    timeline::apply(&mut self.manifest, target, path, value, &mut euler, &prepared.index.nodes);
                }
            }
        }
        timeline::finish_rotations(&mut self.manifest, euler);
    }

    fn evaluate_generators(&mut self, prepared: &Prepared, first: bool) {
        let plan = &prepared.plan;
        self.generators.resize_with(plan.generators.len(), GeneratorOutput::default);
        let ctx = Context {
            manifest: &self.manifest,
            index: &prepared.index,
            worlds: &self.worlds,
            noise: &self.noise,
            time: self.time,
        };
        for (slot, generator) in plan.generators.iter().enumerate() {
            let is_motion_refresh = self.is_motion_refresh && generator.motion.is_some();
            if !first && !generator.is_stale(&self.dirty) && !is_motion_refresh {
                continue;
            }
            let def = &self.manifest.generators[generator.generator];
            let output = &mut self.generators[slot];
            match generator.kind {
                GeneratorKind::Lsystem => {
                    let node = &self.manifest.nodes[generator.node].uid;
                    crate::lsystem::update_system_output(def, node, &mut self.lsystems, self.time, output);
                }
                GeneratorKind::Cloner => {
                    let Some(cloner) = &def.cloner else { continue };
                    let layout = &mut self.cloner_scratch.layout;
                    layout.clear();
                    match &cloner.distribution {
                        Distribution::Modules(m) => {
                            let host = self.manifest.nodes.iter().position(|n| n.generator.as_deref() == Some(m.generator.as_str()));
                            let to_cloner = self.worlds[generator.node].inverse_affine().mul(&host.map_or(Mat4::IDENTITY, |h| self.worlds[h]));
                            crate::lsystem::write_module_layout(m, &self.lsystems, &to_cloner, layout);
                        }
                        other => cloner::write_layout(other, layout),
                    }
                    let motion = generator.motion.as_ref().filter(|program| program.datablocks.iter().all(|datablock| self.motion_datablocks.contains(datablock)));
                    let target = ClonerTarget { node: generator.node, motion };
                    update_cloner_output(&ctx, target, &def.id, cloner, &mut self.cloner_scratch, &mut self.curl_paths, output);
                }
            }
            output.revision += 1;
            for module in &mut output.modules {
                module.scale_slot = self.datablock_scales.iter().position(|entry| entry.datablock == module.datablock);
            }
        }
    }

    fn update_datablock_scales(&mut self) {
        for entry in &mut self.datablock_scales {
            entry.scale = [1.0; 3];
        }
        for link in &self.datablock_channels {
            let Some(value) = self.values[link.channel].as_ref() else { continue };
            let number = match value {
                Value::Text(_) => continue,
                Value::Vector(components) => match components.first() {
                    Some(first) => *first,
                    None => continue,
                },
                other => other.number(),
            };
            let Some(procedural) = self.prepared.manifest.datablocks[link.datablock].procedural.as_ref() else { continue };
            let property = &self.prepared.channels.keys[link.channel].1;
            update_scale(procedural, property, number as f32, &mut self.datablock_scales[link.scale].scale);
        }
    }
}

fn build_datablock_channels(manifest: &Manifest, channels: &Channels, scales: &mut Vec<DatablockScale>) -> Vec<DatablockChannel> {
    let mut links = Vec::new();
    for (channel, (target, _)) in channels.keys.iter().enumerate() {
        let Some(uid) = target.trim_start_matches('/').strip_prefix("datablocks/") else { continue };
        let Some(datablock) = manifest.datablocks.iter().position(|block| block.uid == uid && block.procedural.is_some()) else { continue };
        let scale = match scales.iter().position(|entry| entry.datablock == uid) {
            Some(index) => index,
            None => {
                scales.push(DatablockScale { datablock: uid.to_string(), scale: [1.0; 3] });
                scales.len() - 1
            }
        };
        links.push(DatablockChannel { channel, datablock, scale });
    }
    links
}

fn build_node_scales(manifest: &Manifest, scales: &[DatablockScale]) -> Vec<Option<usize>> {
    manifest
        .nodes
        .iter()
        .map(|node| {
            if node.kind != "mesh" {
                return None;
            }
            let datablock = node.datablock.as_deref()?;
            scales.iter().position(|entry| entry.datablock == datablock)
        })
        .collect()
}

fn update_scale(procedural: &Procedural, property: &str, value: f32, scale: &mut Vec3) {
    match procedural {
        Procedural::Sphere(sphere) if property == "procedural/radius" => {
            if sphere.radius > 0.0 {
                scale.fill(value / sphere.radius);
            }
        }
        Procedural::Plane(plane) => {
            let Some(index) = property.strip_prefix("procedural/size/").and_then(|axis_text| axis_text.parse::<usize>().ok()) else { return };
            let Some(&base) = plane.size.get(index) else { return };
            let Some(axis) = crate::procedural::find_plane_size_axis(&plane.orientation, index) else { return };
            if base > 0.0 {
                scale[axis] = value / base;
            }
        }
        _ => {}
    }
}

impl Index {
    fn build(manifest: &Manifest) -> Self {
        let mut parents = vec![None; manifest.nodes.len()];
        for (i, node) in manifest.nodes.iter().enumerate() {
            for &child in &node.children {
                if let Some(slot) = parents.get_mut(child) {
                    *slot = Some(i);
                }
            }
        }
        Self {
            nodes: manifest.nodes.iter().enumerate().map(|(i, n)| (n.uid.clone(), i)).collect(),
            effectors: manifest.effectors.iter().enumerate().map(|(i, e)| (e.id.clone(), i)).collect(),
            fields: manifest.fields.iter().enumerate().map(|(i, f)| (f.id.clone(), i)).collect(),
            parents,
        }
    }
}

fn local_matrix(node: &Node) -> Mat4 {
    Mat4::from_trs(node.translation, Quat::from_xyzw(node.rotation).normalized(), node.scale)
}

fn node_worlds(manifest: &Manifest, index: &Index) -> Vec<Mat4> {
    let mut worlds: Vec<Option<Mat4>> = vec![None; manifest.nodes.len()];
    for i in 0..manifest.nodes.len() {
        resolve_world(manifest, index, i, &mut worlds, 0);
    }
    worlds.into_iter().map(|w| w.unwrap_or(Mat4::IDENTITY)).collect()
}

fn resolve_world(manifest: &Manifest, index: &Index, i: usize, worlds: &mut [Option<Mat4>], depth: usize) -> Mat4 {
    if let Some(w) = worlds[i] {
        return w;
    }
    let local = local_matrix(&manifest.nodes[i]);
    let world = match index.parents[i] {
        Some(parent) if depth < manifest.nodes.len() => resolve_world(manifest, index, parent, worlds, depth + 1).mul(&local),
        _ => local,
    };
    worlds[i] = Some(world);
    world
}

fn compute_node_visibility(manifest: &Manifest, index: &Index) -> Vec<u8> {
    let nodes = &manifest.nodes;
    (0..nodes.len())
        .map(|start| {
            let mut at = Some(start);
            let mut hops = 0;
            while let Some(i) = at {
                if !nodes[i].visible || hops > nodes.len() {
                    return 0;
                }
                at = index.parents[i];
                hops += 1;
            }
            1
        })
        .collect()
}

fn update_cloner_output(
    ctx: &Context,
    target: ClonerTarget,
    id: &str,
    def: &ClonerDef,
    scratch: &mut ClonerScratch,
    curl_paths: &mut HashMap<(usize, usize), EffectorCache>,
    output: &mut GeneratorOutput,
) {
    let manifest = ctx.manifest;
    let node_index = target.node;
    let slot_meshes: Vec<Vec<(&str, Mat4)>> = def
        .sources
        .iter()
        .map(|uid| ctx.node_index(uid).map(|source| source_meshes(ctx, node_index, source)).unwrap_or_default())
        .collect();
    let mut symbols: Vec<&str> = slot_meshes.iter().flatten().map(|(datablock, _)| *datablock).collect();
    symbols.sort_unstable();
    symbols.dedup();
    output.modules.resize_with(symbols.len(), ModuleOutput::default);
    for (module, &symbol) in output.modules.iter_mut().zip(&symbols) {
        replace_text(&mut module.symbol, symbol);
        replace_text(&mut module.datablock, symbol);
        module.transforms.clear();
        module.scale_slot = None;
    }
    let slots: Vec<Vec<(usize, Mat4)>> = slot_meshes
        .iter()
        .map(|meshes| meshes.iter().filter_map(|(d, m)| Some((symbols.binary_search(d).ok()?, *m))).collect())
        .collect();

    let ClonerScratch { layout, instances, selection, motion } = scratch;
    instances.clear();
    instances.extend(
        layout
            .iter()
            .enumerate()
            .map(|(index, &(position, rotation, scale))| Instance { index, euler: [0.0; 3], rest: position, position, rotation, scale }),
    );
    cloner::write_selection(def, instances.len(), selection);

    let cloner_world = ctx.worlds[node_index];
    if let Some(program) = target.motion {
        let input = MotionInput { program, cloner: def, cloner_world: &cloner_world, instances, selection, slots: &slots };
        let caches = curl_paths.entry((node_index, program.select_curl_slot())).or_default();
        motion::update_output(ctx, &input, caches, motion.entry(node_index).or_default(), &mut output.modules);
        replace_text(&mut output.id, id);
        replace_text(&mut output.node, &manifest.nodes[node_index].uid);
        return;
    }
    for module in &mut output.modules {
        module.motion = None;
    }
    for (slot, reference) in def.effectors.iter().enumerate() {
        if !reference.enabled {
            continue;
        }
        let Some(effector_node) = ctx.node_index(&reference.node) else { continue };
        let Some(effector) = manifest.nodes[effector_node].effector.as_deref().and_then(|id| ctx.effector(id)) else {
            continue;
        };
        let cache = curl_paths.entry((node_index, slot)).or_default();
        effector::apply(ctx, effector, &cloner_world, instances, cache, slot);
    }

    for (it, &slot) in instances.iter().zip(selection.iter()) {
        let clone = Mat4::from_trs(it.position, Quat::from_euler_xyz_degrees(it.euler).mul(it.rotation), it.scale);
        for (module, orientation) in slots.get(slot).into_iter().flatten() {
            output.modules[*module].transforms.push(clone.mul(orientation).0);
        }
    }
    replace_text(&mut output.id, id);
    replace_text(&mut output.node, &manifest.nodes[node_index].uid);
}

pub(crate) fn replace_text(target: &mut String, source: &str) {
    target.clear();
    target.push_str(source);
}

fn source_meshes<'a>(ctx: &Context<'a>, cloner: usize, source: usize) -> Vec<(&'a str, Mat4)> {
    let manifest = ctx.manifest;
    let cloner_line = ancestors(ctx.index, cloner);
    let mut frame = Mat4::IDENTITY;
    for node in ancestors(ctx.index, source).into_iter().take_while(|a| !cloner_line.contains(a)) {
        frame = local_matrix(&manifest.nodes[node]).mul(&frame);
    }
    frame.0[12..15].fill(0.0);
    let mut out = Vec::new();
    let mut stack = vec![(source, frame)];
    while let Some((n, m)) = stack.pop() {
        let node = &manifest.nodes[n];
        match node.datablock.as_deref() {
            Some(datablock) => out.push((datablock, m)),
            None if node.kind == "group" || n == source => {
                for &child in node.children.iter().rev().filter(|&&c| c < manifest.nodes.len()) {
                    stack.push((child, m.mul(&local_matrix(&manifest.nodes[child]))));
                }
            }
            None => {}
        }
    }
    out
}

fn ancestors(index: &Index, node: usize) -> Vec<usize> {
    let mut out = vec![node];
    let mut current = node;
    while let Some(parent) = index.parents[current] {
        if out.contains(&parent) {
            break;
        }
        out.push(parent);
        current = parent;
    }
    out
}

fn collect_descendants(manifest: &Manifest, root: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if out.contains(&node) {
            continue;
        }
        out.push(node);
        stack.extend(manifest.nodes[node].children.iter().copied().filter(|&child| child < manifest.nodes.len()));
    }
    out
}
