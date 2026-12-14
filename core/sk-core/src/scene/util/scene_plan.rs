use crate::manifest::model::{
    ClonerDef, Distribution, Drive, Effector, EffectorParams, Manifest, Shape,
};
use crate::motion::util::find_motion_program;
use crate::scene::model::{
    AnimatedObject, DatablockChannel, DatablockScale, DeformerLink, GeneratorKind, GeneratorPlan,
    Index, ObjectKind, Plan, PropertyChannel,
};
use crate::timeline::model::Channels;
use std::collections::HashMap;

fn collect_positions<T>(items: &[T], predicate: impl Fn(&T) -> bool) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| predicate(item))
        .map(|(position, _)| position)
        .collect()
}

fn collect_descendants(manifest: &Manifest, root: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if out.contains(&node) {
            continue;
        }
        out.push(node);
        stack.extend(
            manifest.nodes[node]
                .children
                .iter()
                .copied()
                .filter(|&child| child < manifest.nodes.len()),
        );
    }
    out
}

fn collect_effector_fields(
    manifest: &Manifest,
    index: &Index,
    effector: &Effector,
    fields: &mut Vec<usize>,
    nodes: &mut Vec<usize>,
    always: &mut bool,
) {
    for field_ref in effector.fields.iter().filter(|entry| entry.enabled) {
        let Some(field_node) = index.nodes.get(&field_ref.node).copied() else {
            continue;
        };
        nodes.extend(collect_ancestors(index, field_node));
        let Some(field_index) = manifest.nodes[field_node]
            .field
            .as_deref()
            .and_then(|id| index.fields.get(id).copied())
        else {
            continue;
        };
        fields.push(field_index);
        if matches!(
            &manifest.fields[field_index].shape,
            Shape::Random(random) if random.drive == Drive::Auto
        ) {
            *always = true;
        }
    }
}

fn collect_cloner_effectors(
    manifest: &Manifest,
    index: &Index,
    cloner: &ClonerDef,
    effectors: &mut Vec<usize>,
    fields: &mut Vec<usize>,
    nodes: &mut Vec<usize>,
    always: &mut bool,
) {
    for reference in cloner.effectors.iter().filter(|entry| entry.enabled) {
        let Some(effector_node) = index.nodes.get(&reference.node).copied() else {
            continue;
        };
        nodes.extend(collect_ancestors(index, effector_node));
        let Some(effector_index) = manifest.nodes[effector_node]
            .effector
            .as_deref()
            .and_then(|id| index.effectors.get(id).copied())
        else {
            continue;
        };
        effectors.push(effector_index);
        let effector = &manifest.effectors[effector_index];
        let target = match &effector.params {
            EffectorParams::Curl(_) => {
                *always = true;
                None
            }
            EffectorParams::Attract(attract) => attract.target.as_deref(),
            EffectorParams::PushApart(push) => push.target.as_deref(),
            _ => None,
        };
        if let Some(target_node) = target.and_then(|uid| index.nodes.get(uid).copied()) {
            nodes.extend(collect_ancestors(index, target_node));
        }
        collect_effector_fields(manifest, index, effector, fields, nodes, always);
    }
}

fn build_cloner_plan(
    manifest: &Manifest,
    index: &Index,
    position: usize,
    node: usize,
    cloner: &ClonerDef,
) -> GeneratorPlan {
    let uses_lsystem = matches!(cloner.distribution, Distribution::Modules(_));
    let mut always = false;
    let mut effectors = Vec::new();
    let mut fields = Vec::new();
    let mut nodes = collect_ancestors(index, node);
    if let Distribution::Modules(modules) = &cloner.distribution
        && let Some(host_node) = manifest
            .nodes
            .iter()
            .position(|entry| entry.generator.as_deref() == Some(modules.generator.as_str()))
    {
        nodes.extend(collect_ancestors(index, host_node));
    }
    collect_cloner_effectors(
        manifest,
        index,
        cloner,
        &mut effectors,
        &mut fields,
        &mut nodes,
        &mut always,
    );
    for source in cloner
        .sources
        .iter()
        .filter_map(|uid| index.nodes.get(uid).copied())
    {
        nodes.extend(collect_ancestors(index, source));
        nodes.extend(collect_descendants(manifest, source));
    }
    for list in [&mut effectors, &mut fields, &mut nodes] {
        list.sort_unstable();
        list.dedup();
    }
    GeneratorPlan {
        kind: GeneratorKind::Cloner,
        generator: position,
        node,
        always,
        uses_lsystem,
        effectors,
        fields,
        nodes,
        motion: None,
    }
}

fn build_animated_objects(
    manifest: &Manifest,
    index: &Index,
    channels: &Channels,
) -> Vec<AnimatedObject> {
    let mut objects: Vec<AnimatedObject> = Vec::new();
    let mut lookup: HashMap<&str, usize> = HashMap::new();
    for (channel, key) in channels.keys.iter().enumerate() {
        let address = key.target.trim_start_matches('/');
        let Some((kind, id)) = address.split_once('/') else {
            continue;
        };
        let (object_kind, targets) = match kind {
            "node" => (
                ObjectKind::Node,
                index
                    .nodes
                    .get(id)
                    .copied()
                    .into_iter()
                    .collect::<Vec<usize>>(),
            ),
            "effectors" => (
                ObjectKind::Effector,
                collect_positions(&manifest.effectors, |effector| effector.id == id),
            ),
            "fields" => (
                ObjectKind::Field,
                collect_positions(&manifest.fields, |field| field.id == id),
            ),
            "generators" => (
                ObjectKind::Generator,
                collect_positions(&manifest.generators, |generator| generator.id == id),
            ),
            _ => continue,
        };
        let slot = *lookup.entry(address).or_insert_with(|| {
            objects.push(AnimatedObject {
                kind: object_kind,
                targets,
                channels: Vec::new(),
            });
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
        .filter(|&channel| !channels.keys[channel].target.starts_with("/node/"))
        .map(|channel| PropertyChannel {
            channel,
            pointer: channels.format_pointer(channel),
        })
        .collect()
}

fn build_generator_plans(
    manifest: &Manifest,
    index: &Index,
    channels: &Channels,
) -> Vec<GeneratorPlan> {
    let find_node = |id: &str| {
        manifest
            .nodes
            .iter()
            .position(|node| node.generator.as_deref() == Some(id))
    };
    let mut plans = Vec::new();
    for (position, def) in manifest
        .generators
        .iter()
        .enumerate()
        .filter(|(_, def)| def.kind == "lsystem")
    {
        let Some(node) = find_node(&def.id) else {
            continue;
        };
        plans.push(GeneratorPlan {
            kind: GeneratorKind::Lsystem,
            generator: position,
            node,
            always: def.lsystem.pulse.is_some(),
            uses_lsystem: false,
            effectors: Vec::new(),
            fields: Vec::new(),
            nodes: Vec::new(),
            motion: None,
        });
    }
    for (position, def) in manifest.generators.iter().enumerate() {
        let Some(cloner) = &def.cloner else {
            continue;
        };
        let Some(node) = find_node(&def.id) else {
            continue;
        };
        let motion = find_motion_program(manifest, index, channels, &def.id, cloner);
        plans.push(GeneratorPlan {
            motion,
            ..build_cloner_plan(manifest, index, position, node, cloner)
        });
    }
    plans
}

fn build_deformer_links(manifest: &Manifest, index: &Index) -> Vec<DeformerLink> {
    let nodes = &manifest.nodes;
    let mut links: Vec<DeformerLink> = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            node.deformer.as_deref().is_some_and(|id| {
                manifest
                    .deformers
                    .iter()
                    .any(|deformer| deformer.id == id && deformer.enabled)
            })
        })
        .filter_map(|(node, _)| {
            let mesh = index.parents[node]?;
            nodes[mesh]
                .datablock
                .is_some()
                .then_some(DeformerLink { mesh, node })
        })
        .collect();
    links.sort_unstable_by(|left, right| {
        left.mesh.cmp(&right.mesh).then(left.node.cmp(&right.node))
    });
    links
}

pub(crate) fn collect_ancestors(index: &Index, node: usize) -> Vec<usize> {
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

fn build_topo_order(parents: &[Option<usize>]) -> Vec<usize> {
    let count = parents.len();
    let mut state = vec![0u8; count];
    let mut order = Vec::with_capacity(count);
    let mut chain = Vec::new();
    for start in 0..count {
        if state[start] != 0 {
            continue;
        }
        chain.clear();
        let mut current = Some(start);
        while let Some(node) = current {
            if state[node] != 0 {
                break;
            }
            state[node] = 1;
            chain.push(node);
            current = parents[node];
        }
        for &node in chain.iter().rev() {
            state[node] = 2;
            order.push(node);
        }
    }
    order
}

pub(crate) fn build_index(manifest: &Manifest) -> Index {
    let mut parents = vec![None; manifest.nodes.len()];
    for (node_index, node) in manifest.nodes.iter().enumerate() {
        for &child in &node.children {
            if let Some(slot) = parents.get_mut(child) {
                *slot = Some(node_index);
            }
        }
    }
    let topo_order = build_topo_order(&parents);
    let nodes = manifest
        .nodes
        .iter()
        .enumerate()
        .map(|(node_index, node)| (node.uid.clone(), node_index))
        .collect();
    let effectors = manifest
        .effectors
        .iter()
        .enumerate()
        .map(|(effector_index, effector)| (effector.id.clone(), effector_index))
        .collect();
    let fields = manifest
        .fields
        .iter()
        .enumerate()
        .map(|(field_index, field)| (field.id.clone(), field_index))
        .collect();
    Index {
        nodes,
        effectors,
        fields,
        parents,
        topo_order,
    }
}

pub(crate) fn build_plan(manifest: &Manifest, index: &Index, channels: &Channels) -> Plan {
    let objects = build_animated_objects(manifest, index, channels);
    let generators = build_generator_plans(manifest, index, channels);
    let lsystem_count = generators
        .iter()
        .filter(|generator| matches!(generator.kind, GeneratorKind::Lsystem))
        .count();
    Plan {
        channel_objects: build_channel_objects(&objects, channels.len()),
        objects,
        properties: build_property_channels(channels),
        lsystem_count,
        generators,
        deformers: build_deformer_links(manifest, index),
    }
}

pub(crate) fn build_datablock_channels(
    manifest: &Manifest,
    channels: &Channels,
    scales: &mut Vec<DatablockScale>,
) -> Vec<DatablockChannel> {
    let mut links = Vec::new();
    for (channel, key) in channels.keys.iter().enumerate() {
        let Some(uid) = key
            .target
            .trim_start_matches('/')
            .strip_prefix("datablocks/")
        else {
            continue;
        };
        let Some(datablock) = manifest
            .datablocks
            .iter()
            .position(|block| block.uid == uid && block.procedural.is_some())
        else {
            continue;
        };
        let scale = match scales.iter().position(|entry| entry.datablock == uid) {
            Some(slot) => slot,
            None => {
                scales.push(DatablockScale {
                    datablock: uid.to_string(),
                    scale: [1.0; 3],
                });
                scales.len() - 1
            }
        };
        links.push(DatablockChannel {
            channel,
            datablock,
            scale,
        });
    }
    links
}

pub(crate) fn build_node_scales(
    manifest: &Manifest,
    scales: &[DatablockScale],
) -> Vec<Option<usize>> {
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
