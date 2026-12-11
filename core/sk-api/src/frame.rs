use std::collections::HashMap;
use std::ops::Range;

use sk_core::manifest::Manifest;
use sk_core::{Scene, Value};

use sk_core::ModuleOutput;
use sk_core::motion::{ModuleMotion, SLOT_MODULE_SCALE};

use crate::v1::{DeformerState, Event, Frame, GeneratorFrame, LSystemFrame, ModuleFrame, MotionFrame, Property, Pulses, Span, Vector, property};

const NODE_ROW_BYTES: usize = 16 * size_of::<f32>();
const COLOR_ROW_BYTES: usize = 4 * size_of::<f32>();
const UNIT_SCALE: [f32; 3] = [1.0; 3];
const CHUNK_FLOATS: usize = 16;

impl Span {
    pub fn range(&self) -> Range<usize> {
        self.offset as usize..self.offset as usize + self.length as usize
    }

    pub fn slice<'a>(span: Option<&Self>, data: &'a [u8]) -> &'a [u8] {
        span.and_then(|s| data.get(s.range())).unwrap_or_default()
    }
}

pub struct Published<'a> {
    pub frame: &'a Frame,
    pub data: &'a [u8],
    pub changed: bool,
}

pub(crate) struct Publisher {
    lookup: Lookup,
    frame: Frame,
    data: Vec<u8>,
    spare: Vec<u8>,
    layout: Vec<usize>,
    next_layout: Vec<usize>,
    modules: Vec<Vec<ModuleTrack>>,
    lsystems: Vec<LSystemTrack>,
    deformers: Vec<DeformerTrack>,
    is_published: bool,
    is_scene_replaced: bool,
}

struct Lookup {
    nodes: HashMap<String, u32>,
    datablocks: HashMap<String, u32>,
    lsystems: HashMap<String, u32>,
}

#[derive(Default)]
struct ModuleTrack {
    transforms: Range<usize>,
    colors: Range<usize>,
    datablock: Option<u32>,
    generator_revision: u64,
    scale: Option<[f32; 3]>,
    revision: u64,
    table: Range<usize>,
    uniforms: Range<usize>,
    table_revision: u64,
}

#[derive(Default)]
struct LSystemTrack {
    rows: Range<usize>,
    params: Option<PulseParams>,
    epoch: u64,
    revision: u64,
}

#[derive(Clone, Copy, PartialEq)]
struct PulseParams {
    count: u32,
    capacity: u32,
    length: f32,
    tail: f32,
    spread: f32,
}

#[derive(Default)]
struct DeformerTrack {
    signature: Vec<f32>,
    scratch: Vec<f32>,
    revision: u64,
}

enum Baseline<'a> {
    InPlace,
    Previous(&'a [u8]),
    Nothing,
}

impl Baseline<'_> {
    fn differs(&self, overwritten: bool, previous: &Range<usize>, written: &[u8]) -> bool {
        match self {
            Baseline::InPlace => overwritten,
            Baseline::Previous(old) => old.get(previous.clone()) != Some(written),
            Baseline::Nothing => true,
        }
    }
}

impl Lookup {
    fn build(manifest: &Manifest) -> Self {
        let lsystems = manifest.generators.iter().filter(|generator| generator.kind == "lsystem").map(|generator| generator.id.as_str());
        Self {
            nodes: index_by_id(manifest.nodes.iter().map(|node| node.uid.as_str())),
            datablocks: index_by_id(manifest.datablocks.iter().map(|block| block.uid.as_str())),
            lsystems: index_by_id(lsystems),
        }
    }
}

fn index_by_id<'a>(ids: impl Iterator<Item = &'a str>) -> HashMap<String, u32> {
    let mut indexes = HashMap::new();
    for (index, id) in ids.enumerate() {
        indexes.entry(id.to_string()).or_insert(index as u32);
    }
    indexes
}

impl Publisher {
    pub(crate) fn new(manifest: &Manifest) -> Self {
        Self {
            lookup: Lookup::build(manifest),
            frame: Frame::default(),
            data: Vec::new(),
            spare: Vec::new(),
            layout: Vec::new(),
            next_layout: Vec::new(),
            modules: Vec::new(),
            lsystems: Vec::new(),
            deformers: Vec::new(),
            is_published: false,
            is_scene_replaced: false,
        }
    }

    pub(crate) fn mark_scene_replaced(&mut self) {
        self.is_scene_replaced = true;
    }

    pub(crate) fn data(&self) -> &[u8] {
        &self.data
    }

    pub(crate) fn publish(&mut self, scene: &mut Scene, module_colors: bool) -> Published<'_> {
        let total = measure_layout(&mut self.next_layout, scene, module_colors);
        let is_in_place = self.is_published && self.next_layout == self.layout;
        if !is_in_place {
            std::mem::swap(&mut self.data, &mut self.spare);
            self.data.clear();
            self.data.resize(total, 0);
        }
        std::mem::swap(&mut self.layout, &mut self.next_layout);
        let Self { lookup, frame, data, spare, modules, lsystems, deformers, is_published, is_scene_replaced, .. } = self;
        let baseline = match (is_in_place, *is_published) {
            (true, _) => Baseline::InPlace,
            (false, true) => Baseline::Previous(spare),
            (false, false) => Baseline::Nothing,
        };
        frame.revision += 1;
        frame.time = scene.time();
        let mut changed = !is_in_place || *is_scene_replaced;
        let mut writer = Writer { data: data.as_mut_slice(), baseline, offset: 0, revision: frame.revision };
        changed |= writer.write_nodes(frame, scene);
        let skips_unevaluated = is_in_place && !*is_scene_replaced;
        changed |= writer.write_generators(&mut frame.generators, modules, scene, lookup, module_colors, skips_unevaluated);
        changed |= writer.write_lsystems(&mut frame.lsystems, lsystems, scene, lookup);
        changed |= update_visibility(&mut frame.node_visible, scene.node_visible());
        changed |= update_deformers(&mut frame.deformers, deformers, scene, lookup, frame.revision);
        changed |= update_properties(&mut frame.properties, scene);
        frame.events.clear();
        frame.events.extend(scene.take_events().into_iter().map(|event| Event { name: event.name }));
        changed |= !frame.events.is_empty();
        *is_published = true;
        *is_scene_replaced = false;
        Published { frame, data: data.as_slice(), changed }
    }
}

fn measure_layout(layout: &mut Vec<usize>, scene: &Scene, module_colors: bool) -> usize {
    layout.clear();
    layout.push(scene.node_worlds().len() * NODE_ROW_BYTES);
    for generator in scene.generators() {
        layout.push(generator.modules.len());
        for module in &generator.modules {
            layout.push(module.transforms.len() * NODE_ROW_BYTES);
            layout.push(if module_colors { module.transforms.len() * COLOR_ROW_BYTES } else { 0 });
            layout.push(compute_motion_bytes(module));
        }
    }
    for output in scene.select_lsystem_outputs() {
        let rows = scene.lsystem(&output.id).and_then(|system| system.pulses()).map(|table| table.rows.len() * size_of::<f32>());
        layout.push(rows.map_or(0, |bytes| bytes + 1));
    }
    let modules = scene.generators().iter().flat_map(|generator| &generator.modules);
    let module_bytes: usize = modules.map(|module| module.transforms.len() * (NODE_ROW_BYTES + if module_colors { COLOR_ROW_BYTES } else { 0 }) + compute_motion_bytes(module)).sum();
    let pulses = scene.select_lsystem_outputs().iter().filter_map(|output| scene.lsystem(&output.id).and_then(|system| system.pulses()));
    let pulse_bytes: usize = pulses.map(|table| table.rows.len() * size_of::<f32>()).sum();
    scene.node_worlds().len() * NODE_ROW_BYTES + module_bytes + pulse_bytes
}

struct Writer<'a> {
    data: &'a mut [u8],
    baseline: Baseline<'a>,
    offset: usize,
    revision: u64,
}

impl Writer<'_> {
    fn claim(&mut self, bytes: usize) -> Range<usize> {
        let range = self.offset..self.offset + bytes;
        self.offset = range.end;
        range
    }

    fn write_rows<const N: usize>(&mut self, range: &Range<usize>, previous: &Range<usize>, rows: impl Iterator<Item = [f32; N]>) -> bool {
        let overwritten = store_rows(&mut self.data[range.clone()], rows);
        self.baseline.differs(overwritten, previous, &self.data[range.clone()])
    }

    fn write_floats(&mut self, range: &Range<usize>, previous: &Range<usize>, values: &[f32]) -> bool {
        let overwritten = store_floats(&mut self.data[range.clone()], values);
        self.baseline.differs(overwritten, previous, &self.data[range.clone()])
    }

    fn write_nodes(&mut self, frame: &mut Frame, scene: &Scene) -> bool {
        frame.changed_nodes.clear();
        let worlds = scene.node_worlds();
        let region = self.claim(worlds.len() * NODE_ROW_BYTES);
        for (node, world) in worlds.iter().enumerate() {
            let row = region.start + node * NODE_ROW_BYTES..region.start + (node + 1) * NODE_ROW_BYTES;
            if self.write_rows(&row, &row, std::iter::once(scale_columns(world.0, scene.find_node_scale(node)))) {
                frame.changed_nodes.push(node as u32);
            }
        }
        frame.node_worlds = Some(span(region));
        !frame.changed_nodes.is_empty()
    }

    fn write_generators(
        &mut self,
        frames: &mut Vec<GeneratorFrame>,
        tracks: &mut Vec<Vec<ModuleTrack>>,
        scene: &Scene,
        lookup: &Lookup,
        module_colors: bool,
        skips_unevaluated: bool,
    ) -> bool {
        let generators = scene.generators();
        frames.resize_with(generators.len(), GeneratorFrame::default);
        tracks.resize_with(generators.len(), Vec::new);
        let mut changed = false;
        for ((frame, generator), modules) in frames.iter_mut().zip(generators).zip(tracks.iter_mut()) {
            frame.node = lookup.nodes.get(&generator.node).copied();
            frame.modules.resize_with(generator.modules.len(), ModuleFrame::default);
            modules.resize_with(generator.modules.len(), ModuleTrack::default);
            for ((module_frame, module), track) in frame.modules.iter_mut().zip(&generator.modules).zip(modules.iter_mut()) {
                let scale = scene.find_module_scale(module);
                let datablock = lookup.datablocks.get(&module.datablock).copied();
                let motion = module.motion.as_ref();
                let count = motion.map_or(module.transforms.len(), |motion| motion.rows);
                let transforms = self.claim(module.transforms.len() * NODE_ROW_BYTES);
                let colors = self.claim(if module_colors { module.transforms.len() * COLOR_ROW_BYTES } else { 0 });
                let table = self.claim(motion.map_or(0, |motion| motion.table.len() * size_of::<f32>()));
                let uniforms = self.claim(motion.map_or(0, |motion| motion.uniforms.len() * COLOR_ROW_BYTES));
                let is_unevaluated = skips_unevaluated && track.generator_revision == generator.revision && track.scale == scale;
                let mut differs = datablock != track.datablock;
                if !is_unevaluated {
                    differs |= match scale {
                        Some(_) => self.write_rows(&transforms, &track.transforms, module.transforms.iter().map(|transform| scale_columns(*transform, scale))),
                        None => self.write_floats(&transforms, &track.transforms, module.transforms.as_flattened()),
                    };
                    if module_colors {
                        differs |= self.write_rows(&colors, &track.colors, module.select_colors());
                    }
                    if let Some(motion) = motion {
                        let is_table_kept = skips_unevaluated && track.table_revision == motion.table_revision;
                        if !is_table_kept {
                            differs |= self.write_floats(&table, &track.table, &motion.table);
                        }
                        differs |= self.write_rows(&uniforms, &track.uniforms, select_motion_uniforms(motion, scale));
                    }
                }
                if differs || track.revision == 0 {
                    track.revision = self.revision;
                    changed = true;
                }
                module_frame.count = count as u32;
                module_frame.transforms = Some(span(transforms.clone()));
                module_frame.colors = module_colors.then(|| span(colors.clone()));
                module_frame.datablock = datablock;
                module_frame.revision = track.revision;
                module_frame.motion = motion.map(|motion| MotionFrame {
                    table: Some(span(table.clone())),
                    width: motion.width,
                    table_revision: motion.table_revision,
                    uniforms: Some(span(uniforms.clone())),
                });
                let table_revision = motion.map_or(0, |motion| motion.table_revision);
                *track = ModuleTrack {
                    transforms,
                    colors,
                    datablock,
                    generator_revision: generator.revision,
                    scale,
                    revision: track.revision,
                    table,
                    uniforms,
                    table_revision,
                };
            }
        }
        changed
    }

    fn write_lsystems(&mut self, frames: &mut Vec<LSystemFrame>, tracks: &mut Vec<LSystemTrack>, scene: &Scene, lookup: &Lookup) -> bool {
        let outputs = scene.select_lsystem_outputs();
        frames.resize_with(outputs.len(), LSystemFrame::default);
        tracks.resize_with(outputs.len(), LSystemTrack::default);
        let mut changed = false;
        for ((frame, output), track) in frames.iter_mut().zip(outputs).zip(tracks.iter_mut()) {
            let system = scene.lsystem(&output.id);
            frame.lsystem = lookup.lsystems.get(&output.id).copied();
            frame.node = lookup.nodes.get(&output.node).copied();
            frame.epoch = system.map_or(0, |s| s.epoch());
            changed |= frame.epoch != track.epoch;
            track.epoch = frame.epoch;
            let table = system.and_then(|s| s.pulses());
            let rows = self.claim(table.map_or(0, |pulses| pulses.rows.len() * size_of::<f32>()));
            let params = table.map(|pulses| PulseParams {
                count: pulses.count,
                capacity: pulses.capacity,
                length: pulses.length,
                tail: pulses.tail,
                spread: pulses.spread,
            });
            let mut differs = params != track.params;
            if let Some(pulses) = table {
                differs |= self.write_floats(&rows, &track.rows, &pulses.rows);
            }
            if differs || track.revision == 0 {
                track.revision = self.revision;
                changed = true;
            }
            frame.pulses = table.map(|pulses| Pulses {
                rows: Some(span(rows.clone())),
                count: pulses.count,
                capacity: pulses.capacity,
                length: pulses.length,
                tail: pulses.tail,
                spread: pulses.spread,
            });
            frame.pulses_revision = track.revision;
            track.rows = rows;
            track.params = params;
        }
        changed
    }
}

fn update_visibility(current: &mut Vec<u8>, visible: &[u8]) -> bool {
    if current.as_slice() == visible {
        return false;
    }
    current.clear();
    current.extend_from_slice(visible);
    true
}

fn update_deformers(frames: &mut Vec<DeformerState>, tracks: &mut Vec<DeformerTrack>, scene: &Scene, lookup: &Lookup, revision: u64) -> bool {
    let mut count = 0;
    let mut changed = false;
    for uid in scene.deformed_node_uids() {
        let frame = next_slot(frames, count);
        let track = next_slot(tracks, count);
        scene.write_deformer_signature(uid, &mut track.scratch);
        if track.scratch != track.signature || track.revision == 0 {
            std::mem::swap(&mut track.scratch, &mut track.signature);
            track.revision = revision;
            changed = true;
        }
        frame.node = lookup.nodes.get(uid).copied().unwrap_or_default();
        frame.revision = track.revision;
        count += 1;
    }
    frames.truncate(count);
    tracks.truncate(count);
    changed
}

fn update_properties(properties: &mut Vec<Property>, scene: &Scene) -> bool {
    let mut count = 0;
    for update in scene.select_changed_properties() {
        let property = next_slot(properties, count);
        property.index = update.index as u32;
        assign_value(&mut property.value, update.value);
        count += 1;
    }
    properties.truncate(count);
    count > 0
}

fn assign_value(slot: &mut Option<property::Value>, value: &Value) {
    match value {
        Value::Number(number) => *slot = Some(property::Value::Number(*number)),
        Value::Bool(flag) => *slot = Some(property::Value::Flag(*flag)),
        Value::Text(text) => match slot {
            Some(property::Value::Text(current)) => current.clone_from(text),
            _ => *slot = Some(property::Value::Text(text.clone())),
        },
        Value::Vector(components) => match slot {
            Some(property::Value::Vector(current)) => current.components.clone_from(components),
            _ => *slot = Some(property::Value::Vector(Vector { components: components.clone() })),
        },
    }
}

fn next_slot<T: Default>(items: &mut Vec<T>, index: usize) -> &mut T {
    if index == items.len() {
        items.push(T::default());
    }
    &mut items[index]
}

fn compute_motion_bytes(module: &ModuleOutput) -> usize {
    module.motion.as_ref().map_or(0, |motion| motion.table.len() * size_of::<f32>() + motion.uniforms.len() * COLOR_ROW_BYTES)
}

fn select_motion_uniforms(motion: &ModuleMotion, scale: Option<[f32; 3]>) -> impl Iterator<Item = [f32; 4]> + '_ {
    let [x, y, z] = scale.unwrap_or(UNIT_SCALE);
    motion.uniforms.iter().enumerate().map(move |(slot, row)| if slot == SLOT_MODULE_SCALE { [x, y, z, 0.0] } else { *row })
}

fn scale_columns(mut transform: [f32; 16], scale: Option<[f32; 3]>) -> [f32; 16] {
    let Some(scale) = scale else { return transform };
    for (column, factor) in scale.iter().enumerate() {
        for value in &mut transform[column * 4..column * 4 + 4] {
            *value *= factor;
        }
    }
    transform
}

fn store_rows<const N: usize>(out: &mut [u8], rows: impl Iterator<Item = [f32; N]>) -> bool {
    let mut overwritten = false;
    for (target, row) in out.chunks_exact_mut(N * size_of::<f32>()).zip(rows) {
        overwritten |= store_chunk(target, &row);
    }
    overwritten
}

fn store_floats(out: &mut [u8], values: &[f32]) -> bool {
    let mut overwritten = false;
    for (target, chunk) in out.chunks_mut(CHUNK_FLOATS * size_of::<f32>()).zip(values.chunks(CHUNK_FLOATS)) {
        overwritten |= store_chunk(target, chunk);
    }
    overwritten
}

fn store_chunk(target: &mut [u8], values: &[f32]) -> bool {
    let mut bytes = [0u8; CHUNK_FLOATS * size_of::<f32>()];
    let encoded = &mut bytes[..target.len()];
    for (slot, value) in encoded.chunks_exact_mut(size_of::<f32>()).zip(values) {
        slot.copy_from_slice(&value.to_le_bytes());
    }
    if target == encoded {
        return false;
    }
    target.copy_from_slice(encoded);
    true
}

fn span(range: Range<usize>) -> Span {
    Span { offset: range.start as u32, length: range.len() as u32 }
}
