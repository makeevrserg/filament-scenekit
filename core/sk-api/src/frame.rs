use std::ops::Range;

use sk_core::{Scene, Value};

use crate::v1::{DeformerSignature, Event, Frame, GeneratorFrame, LSystemFrame, LayerState, ModuleFrame, Property, Pulses, Span, Vector, property};

impl Span {
    pub fn range(&self) -> Range<usize> {
        self.offset as usize..self.offset as usize + self.length as usize
    }

    pub fn slice<'a>(span: Option<&Self>, data: &'a [u8]) -> &'a [u8] {
        span.and_then(|s| data.get(s.range())).unwrap_or_default()
    }
}

pub(crate) fn build(scene: &mut Scene, parents: &[Option<usize>], module_colors: bool, data: &mut Vec<u8>) -> Frame {
    data.clear();
    let mut frame = Frame {
        time: scene.time(),
        node_worlds: Some(push_rows(data, scene.node_worlds().iter().map(|m| &m.0))),
        node_visible: node_visible(scene, parents),
        generators: generators(scene, module_colors, data),
        properties: properties(scene),
        events: Vec::new(),
        layer_states: scene.layer_states().into_iter().map(|(layer, state)| LayerState { layer, state }).collect(),
        lsystems: lsystems(scene, data),
        deformers: scene
            .deformed_nodes()
            .into_iter()
            .map(|node| DeformerSignature { signature: scene.deformer_signature(&node), node })
            .collect(),
    };
    frame.events = scene.take_events().into_iter().map(|event| Event { name: event.name }).collect();
    frame
}

fn node_visible(scene: &Scene, parents: &[Option<usize>]) -> Vec<u8> {
    let nodes = &scene.manifest().nodes;
    (0..nodes.len())
        .map(|start| {
            let mut at = Some(start);
            let mut hops = 0;
            while let Some(i) = at {
                if !nodes[i].visible || hops > nodes.len() {
                    return 0;
                }
                at = parents.get(i).copied().flatten();
                hops += 1;
            }
            1
        })
        .collect()
}

fn generators(scene: &Scene, module_colors: bool, data: &mut Vec<u8>) -> Vec<GeneratorFrame> {
    scene
        .generators()
        .iter()
        .map(|g| GeneratorFrame {
            id: g.id.clone(),
            node: g.node.clone(),
            modules: g
                .modules
                .iter()
                .map(|m| ModuleFrame {
                    symbol: m.symbol.clone(),
                    datablock: m.datablock.clone(),
                    count: m.transforms.len() as u32,
                    transforms: Some(push_rows(data, m.transforms.iter())),
                    colors: module_colors.then(|| push_rows(data, m.colors.iter())),
                })
                .collect(),
        })
        .collect()
}

fn properties(scene: &Scene) -> Vec<Property> {
    scene
        .properties()
        .into_iter()
        .map(|(pointer, value)| Property {
            pointer,
            value: Some(match value {
                Value::Number(n) => property::Value::Number(n),
                Value::Bool(b) => property::Value::Flag(b),
                Value::Text(t) => property::Value::Text(t),
                Value::Vector(components) => property::Value::Vector(Vector { components }),
            }),
        })
        .collect()
}

fn lsystems(scene: &Scene, data: &mut Vec<u8>) -> Vec<LSystemFrame> {
    let manifest = scene.manifest();
    manifest
        .generators
        .iter()
        .filter(|g| g.kind == "lsystem")
        .filter_map(|g| {
            let node = manifest.nodes.iter().find(|n| n.generator.as_deref() == Some(g.id.as_str()))?;
            let system = scene.lsystem(&g.id);
            Some(LSystemFrame {
                id: g.id.clone(),
                node: node.uid.clone(),
                epoch: system.map_or(0, |s| s.epoch()),
                pulses: system.and_then(|s| s.pulses()).map(|table| Pulses {
                    rows: Some(push_floats(data, &table.rows)),
                    count: table.count,
                    capacity: table.capacity,
                    length: table.length,
                    tail: table.tail,
                    spread: table.spread,
                }),
            })
        })
        .collect()
}

fn push_rows<'a, const N: usize>(data: &mut Vec<u8>, rows: impl ExactSizeIterator<Item = &'a [f32; N]>) -> Span {
    let start = data.len();
    data.resize(start + rows.len() * N * size_of::<f32>(), 0);
    for (out, row) in data[start..].chunks_exact_mut(N * size_of::<f32>()).zip(rows) {
        for (bytes, value) in out.chunks_exact_mut(size_of::<f32>()).zip(row) {
            bytes.copy_from_slice(&value.to_le_bytes());
        }
    }
    span(start, data.len())
}

fn push_floats(data: &mut Vec<u8>, values: &[f32]) -> Span {
    let start = data.len();
    data.resize(start + values.len() * size_of::<f32>(), 0);
    for (bytes, value) in data[start..].chunks_exact_mut(size_of::<f32>()).zip(values) {
        bytes.copy_from_slice(&value.to_le_bytes());
    }
    span(start, data.len())
}

fn span(start: usize, end: usize) -> Span {
    Span { offset: start as u32, length: (end - start) as u32 }
}
