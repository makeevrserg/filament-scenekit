use std::collections::HashMap;

use crate::cloner;
use crate::effector::{self, EffectorCache};
use crate::manifest::{ClonerDef, Effector, Field, Manifest, Node};
use crate::math::{Mat4, Quat, Vec3};
use crate::noise::{Noise, Perlin};
use crate::bindings::Bindings;
use crate::graph::{Graph, Inputs};
use crate::statemachine::{Machine, SceneEvent};
use crate::timeline::{self, Channels};
use crate::value::Value;

const STEPS_PER_SECOND: f64 = 60.0;
const STEP_NS: f64 = 1e9 / STEPS_PER_SECOND;
const STEP_MS: f64 = 1000.0 / STEPS_PER_SECOND;

pub struct Scene {
    base: Manifest,
    manifest: Manifest,
    channels: Channels,
    base_values: Vec<Option<Value>>,
    doc: Vec<Option<Value>>,
    rest: Vec<Option<Value>>,
    values: Vec<Option<Value>>,
    machine: Machine,
    graph: Graph,
    bindings: Bindings,
    events: Vec<SceneEvent>,
    index: Index,
    noise: Box<dyn Noise>,
    time: f64,
    pending_ns: f64,
    steps: u64,
    worlds: Vec<Mat4>,
    generators: Vec<GeneratorOutput>,
    curl_paths: HashMap<(usize, usize), EffectorCache>,
    lsystems: HashMap<String, crate::lsystem::LSystem>,
}

#[derive(Debug, Clone)]
pub struct GeneratorOutput {
    pub id: String,
    pub node: String,
    pub modules: Vec<ModuleOutput>,
}

#[derive(Debug, Clone)]
pub struct ModuleOutput {
    pub symbol: String,
    pub datablock: String,
    pub transforms: Vec<[f32; 16]>,
    pub colors: Vec<[f32; 4]>,
}

pub(crate) struct Context<'a> {
    pub manifest: &'a Manifest,
    pub index: &'a Index,
    pub worlds: &'a [Mat4],
    pub noise: &'a dyn Noise,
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
    nodes: HashMap<String, usize>,
    effectors: HashMap<String, usize>,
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
        Self::with_noise(json, Box::new(Perlin::default()))
    }

    pub fn with_noise(json: &str, noise: Box<dyn Noise>) -> Result<Self, serde_json::Error> {
        let raw: serde_json::Value = serde_json::from_str(json)?;
        let base: Manifest = serde_json::from_value(raw.clone())?;
        let index = Index::build(&base);
        let mut channels = Channels::default();
        let mut events = Vec::new();
        let machine = Machine::new(&base, &mut channels, &mut events);
        let graph = Graph::new(base.bindings_graph.as_ref(), &mut channels);
        let base_values: Vec<Option<Value>> =
            channels.keys.iter().map(|(target, path)| timeline::base_value(&base, &raw, target, path)).collect();
        let bindings = Bindings::new(&base.bindings);
        let mut scene = Self {
            manifest: base.clone(),
            base,
            doc: base_values.clone(),
            rest: base_values.clone(),
            values: base_values.clone(),
            base_values,
            channels,
            machine,
            graph,
            bindings,
            events,
            index,
            noise,
            time: 0.0,
            pending_ns: 0.0,
            steps: 0,
            worlds: Vec::new(),
            generators: Vec::new(),
            curl_paths: HashMap::new(),
            lsystems: HashMap::new(),
        };
        scene.step(false, None);
        scene.evaluate();
        scene.rest.clone_from(&scene.doc);
        Ok(scene)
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

    pub fn properties(&self) -> Vec<(String, Value)> {
        (0..self.channels.len())
            .filter(|&i| !self.channels.keys[i].0.starts_with("/node/"))
            .filter_map(|i| Some((self.channels.pointer(i), self.values[i].clone()?)))
            .collect()
    }

    pub fn deformed_nodes(&self) -> Vec<String> {
        let mut out: Vec<String> = self.deformers_by_mesh().into_iter().map(|(mesh, _)| self.manifest.nodes[mesh].uid.clone()).collect();
        out.dedup();
        out
    }

    pub fn deform_mesh(&self, node_uid: &str, positions: &mut [f32], normals: &mut [f32]) {
        let Some(&mesh) = self.index.nodes.get(node_uid) else { return };
        for (target, deformer_node) in self.deformers_by_mesh() {
            if target != mesh {
                continue;
            }
            let node = &self.manifest.nodes[deformer_node];
            let Some(def) = node.deformer.as_deref().and_then(|id| self.manifest.deformers.iter().find(|d| d.id == id)) else { continue };
            let crate::deformer::DeformerParams::Bend(bend) = &def.params else { continue };
            let frame = crate::deformer::Frame::of(node);
            for (i, p) in positions.chunks_exact_mut(3).enumerate() {
                let mut v = [p[0], p[1], p[2]];
                let normal = normals.get_mut(3 * i..3 * i + 3);
                match normal {
                    Some(n) => {
                        let mut nv = [n[0], n[1], n[2]];
                        bend.apply(&frame, &mut v, Some(&mut nv));
                        n.copy_from_slice(&nv);
                    }
                    None => bend.apply(&frame, &mut v, None),
                }
                p.copy_from_slice(&v);
            }
        }
    }

    pub fn deformer_signature(&self, node_uid: &str) -> Vec<f32> {
        let Some(&mesh) = self.index.nodes.get(node_uid) else { return Vec::new() };
        let mut out = Vec::new();
        for (target, deformer_node) in self.deformers_by_mesh() {
            if target != mesh {
                continue;
            }
            let node = &self.manifest.nodes[deformer_node];
            out.extend(node.translation);
            out.extend(node.rotation);
            out.extend(node.scale);
            if let Some(crate::deformer::DeformerParams::Bend(bend)) =
                node.deformer.as_deref().and_then(|id| self.manifest.deformers.iter().find(|d| d.id == id)).map(|d| &d.params)
            {
                out.extend(bend.size);
                out.extend([bend.strength, bend.angle, f32::from(u8::from(bend.keep_length))]);
            }
        }
        out
    }

    fn deformers_by_mesh(&self) -> Vec<(usize, usize)> {
        let nodes = &self.manifest.nodes;
        let mut out: Vec<(usize, usize)> = nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.deformer.as_deref().is_some_and(|id| self.manifest.deformers.iter().any(|d| d.id == id && d.enabled)))
            .filter_map(|(i, _)| {
                let parent = self.index.parents[i]?;
                nodes[parent].datablock.is_some().then_some((parent, i))
            })
            .collect();
        out.sort_unstable();
        out
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn node_worlds(&self) -> &[Mat4] {
        &self.worlds
    }

    pub fn generators(&self) -> &[GeneratorOutput] {
        &self.generators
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
            let mut io = Inputs { bindings: &mut self.bindings, dt_ms, values: &self.doc, base: &self.base_values };
            self.graph.pre(&mut io);
        }
        if machine_dt_ms.is_some() {
            self.machine.step(dt_ms, &mut self.bindings, &mut self.events);
        }
        self.bindings.end_step();
    }

    fn evaluate(&mut self) {
        for (ch, v) in self.machine.take_resets() {
            self.rest[ch] = Some(v);
        }
        self.doc.clone_from(&self.rest);
        self.machine.pose(&self.bindings, &mut self.doc);
        let mut current = self.doc.clone();
        if !self.graph.is_empty() {
            let mut io = Inputs { bindings: &mut self.bindings, dt_ms: 0.0, values: &self.doc, base: &self.base_values };
            for (ch, v) in self.graph.post(&mut io) {
                current[ch] = Some(v);
            }
        }
        self.values = current;
        if !self.channels.keys.is_empty() {
            self.manifest.nodes.clone_from(&self.base.nodes);
            self.manifest.effectors.clone_from(&self.base.effectors);
            self.manifest.fields.clone_from(&self.base.fields);
            self.manifest.generators.clone_from(&self.base.generators);
            let mut euler = HashMap::new();
            for (i, value) in self.values.iter().enumerate() {
                if let Some(value) = value {
                    let (target, path) = &self.channels.keys[i];
                    timeline::apply(&mut self.manifest, target, path, value, &mut euler, &self.index.nodes);
                }
            }
            timeline::finish_rotations(&mut self.manifest, euler);
        }
        self.worlds = node_worlds(&self.manifest, &self.index);
        let ctx = Context {
            manifest: &self.manifest,
            index: &self.index,
            worlds: &self.worlds,
            noise: self.noise.as_ref(),
            time: self.time,
        };
        let mut outputs = crate::lsystem::evaluate_all(&self.manifest, &mut self.lsystems, self.time);
        for def in &self.manifest.generators {
            let Some(cloner) = &def.cloner else { continue };
            let Some(node_index) = self.manifest.nodes.iter().position(|n| n.generator.as_deref() == Some(def.id.as_str()))
            else {
                continue;
            };
            let layout = match &cloner.distribution {
                crate::manifest::Distribution::Modules(m) => {
                    let host = self.manifest.nodes.iter().position(|n| n.generator.as_deref() == Some(m.generator.as_str()));
                    let to_cloner = self.worlds[node_index].inverse_affine().mul(&host.map_or(Mat4::IDENTITY, |h| self.worlds[h]));
                    crate::lsystem::module_layout(m, &self.lsystems, &to_cloner)
                }
                other => cloner::layout(other).into_iter().map(|(p, q)| (p, q, [1.0; 3])).collect(),
            };
            outputs.push(evaluate_cloner(&ctx, node_index, &def.id, cloner, layout, &mut self.curl_paths));
        }
        self.generators = outputs;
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

fn evaluate_cloner(
    ctx: &Context,
    node_index: usize,
    id: &str,
    def: &ClonerDef,
    layout: Vec<(Vec3, Quat, Vec3)>,
    curl_paths: &mut HashMap<(usize, usize), EffectorCache>,
) -> GeneratorOutput {
    let manifest = ctx.manifest;
    let slot_meshes: Vec<Vec<(&str, Mat4)>> = def
        .sources
        .iter()
        .map(|uid| ctx.node_index(uid).map(|source| source_meshes(ctx, node_index, source)).unwrap_or_default())
        .collect();
    let mut symbols: Vec<&str> = slot_meshes.iter().flatten().map(|(datablock, _)| *datablock).collect();
    symbols.sort_unstable();
    symbols.dedup();
    let mut modules: Vec<ModuleOutput> = symbols
        .iter()
        .map(|&s| ModuleOutput { symbol: s.to_string(), datablock: s.to_string(), transforms: Vec::new(), colors: Vec::new() })
        .collect();
    let slots: Vec<Vec<(usize, Mat4)>> = slot_meshes
        .iter()
        .map(|meshes| meshes.iter().filter_map(|(d, m)| Some((symbols.binary_search(d).ok()?, *m))).collect())
        .collect();

    let mut instances: Vec<Instance> = layout
        .into_iter()
        .enumerate()
        .map(|(index, (position, rotation, scale))| Instance { index, euler: [0.0; 3], rest: position, position, rotation, scale })
        .collect();
    let selection = cloner::select(def, instances.len());

    let cloner_world = ctx.worlds[node_index];
    for (slot, reference) in def.effectors.iter().enumerate() {
        if !reference.enabled {
            continue;
        }
        let Some(effector_node) = ctx.node_index(&reference.node) else { continue };
        let Some(effector) = manifest.nodes[effector_node].effector.as_deref().and_then(|id| ctx.effector(id)) else {
            continue;
        };
        let cache = curl_paths.entry((node_index, slot)).or_default();
        effector::apply(ctx, effector, &cloner_world, &mut instances, cache, slot);
    }

    for (it, &slot) in instances.iter().zip(&selection) {
        let clone = Mat4::from_trs(it.position, Quat::from_euler_xyz_degrees(it.euler).mul(it.rotation), it.scale);
        for (module, orientation) in slots.get(slot).into_iter().flatten() {
            modules[*module].transforms.push(clone.mul(orientation).0);
            modules[*module].colors.push([1.0; 4]);
        }
    }
    GeneratorOutput { id: id.to_string(), node: manifest.nodes[node_index].uid.clone(), modules }
}

fn source_meshes<'a>(ctx: &Context<'a>, cloner: usize, source: usize) -> Vec<(&'a str, Mat4)> {
    let manifest = ctx.manifest;
    let cloner_line = ancestors(ctx, cloner);
    let mut frame = Mat4::IDENTITY;
    for node in ancestors(ctx, source).into_iter().take_while(|a| !cloner_line.contains(a)) {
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

fn ancestors(ctx: &Context, node: usize) -> Vec<usize> {
    let mut out = vec![node];
    let mut current = node;
    while let Some(parent) = ctx.index.parents[current] {
        if out.contains(&parent) {
            break;
        }
        out.push(parent);
        current = parent;
    }
    out
}
