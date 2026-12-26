use crate::frame::model::{DeformerTrack, FrameLookup};
use crate::v1::{DeformerState, Property, Vector, property};
use sk_core::scene::model::{PropertyUpdate, Scene};
use sk_core::value::model::Value;

fn build_empty_deformer_track() -> DeformerTrack {
    DeformerTrack {
        signature: Vec::new(),
        scratch: Vec::new(),
        revision: 0,
    }
}

fn resolve_deformer_track(items: &mut Vec<DeformerTrack>, index: usize) -> &mut DeformerTrack {
    if index == items.len() {
        items.push(build_empty_deformer_track());
    }
    &mut items[index]
}

fn resolve_default_slot<T: Default>(items: &mut Vec<T>, index: usize) -> &mut T {
    if index == items.len() {
        items.push(T::default());
    }
    &mut items[index]
}

fn assign_property_value(slot: &mut Option<property::Value>, value: &Value) {
    match value {
        Value::Number(number) => *slot = Some(property::Value::Number(*number)),
        Value::Bool(flag) => *slot = Some(property::Value::Flag(*flag)),
        Value::Text(text) => match slot {
            Some(property::Value::Text(current)) => current.clone_from(text),
            _ => *slot = Some(property::Value::Text(text.clone())),
        },
        Value::Vector(components) => match slot {
            Some(property::Value::Vector(current)) => current.components.clone_from(components),
            _ => {
                *slot = Some(property::Value::Vector(Vector {
                    components: components.clone(),
                }));
            }
        },
    }
}

pub(crate) fn update_visibility(current: &mut Vec<u8>, visible: &[u8]) -> bool {
    if current.as_slice() == visible {
        return false;
    }
    current.clear();
    current.extend_from_slice(visible);
    true
}

pub(crate) fn update_deformers(
    frames: &mut Vec<DeformerState>,
    tracks: &mut Vec<DeformerTrack>,
    scene: &Scene,
    lookup: &FrameLookup,
    revision: u64,
) -> bool {
    let mut count = 0;
    let mut changed = false;
    for uid in scene.select_deformed_node_uids() {
        let frame = resolve_default_slot(frames, count);
        let track = resolve_deformer_track(tracks, count);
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

pub(crate) fn update_properties(
    properties: &mut Vec<Property>,
    scene: &Scene,
    force_all: bool,
) -> bool {
    let mut count = 0;
    let mut write_update = |update: PropertyUpdate<'_>| {
        let property = resolve_default_slot(properties, count);
        property.index = update.index as u32;
        assign_property_value(&mut property.value, update.value);
        count += 1;
    };
    if force_all {
        for update in scene.select_all_properties() {
            write_update(update);
        }
    } else {
        for update in scene.select_changed_properties() {
            write_update(update);
        }
    }
    properties.truncate(count);
    count > 0
}
