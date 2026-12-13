use crate::curl::util::{LIFE_CYCLE_MAX_CLONES, compute_path_points};
use crate::manifest::model::{ClonerDef, Distribution, Effector, EffectorParams, Manifest};
use crate::motion::model::{EffectorSlot, MotionEffectors, MotionProgram};
use crate::scene::model::Index;
use crate::timeline::model::Channels;

const ANIMATED_CURL_PARAMS: [&str; 8] = [
    "params/follow",
    "params/align",
    "params/phase",
    "params/birthSpread",
    "params/fadeIn",
    "params/fadeOut",
    "params/timeScale",
    "params/loopPeriod",
];
const GRID_SIZE_PREFIX: &str = "cloner/distribution/size";
const PARAMS_PREFIX: &str = "params/";

fn is_animation_allowed(
    channels: &Channels,
    target: &str,
    is_animatable: impl Fn(&str) -> bool,
) -> bool {
    channels
        .keys
        .iter()
        .filter(|entry| entry.target == target)
        .all(|entry| is_animatable(&entry.property))
}

fn is_effector_static(
    effector: &Effector,
    channels: &Channels,
    is_animatable: impl Fn(&str) -> bool,
) -> bool {
    let has_fields = effector.fields.iter().any(|field| field.enabled);
    let target = format!("/effectors/{}", effector.id);
    !has_fields && is_animation_allowed(channels, &target, is_animatable)
}

fn is_attract_supported(effector: &Effector, channels: &Channels) -> bool {
    let EffectorParams::Attract(attract) = &effector.params else {
        return false;
    };
    attract.spread == 0.0
        && is_effector_static(effector, channels, |path| {
            path == "params/strength" || path.starts_with("params/point")
        })
}

fn is_random_supported(effector: &Effector, channels: &Channels) -> bool {
    matches!(effector.params, EffectorParams::Random(_))
        && is_effector_static(effector, channels, |path| path.starts_with(PARAMS_PREFIX))
}

fn resolve_effector_slots(
    manifest: &Manifest,
    index: &Index,
    cloner: &ClonerDef,
) -> Vec<EffectorSlot> {
    let mut slots = Vec::new();
    for (slot, reference) in cloner.effectors.iter().enumerate() {
        if !reference.enabled {
            continue;
        }
        let Some(&node) = index.nodes.get(&reference.node) else {
            continue;
        };
        let Some(&effector) = manifest.nodes[node]
            .effector
            .as_deref()
            .and_then(|id| index.effectors.get(id))
        else {
            continue;
        };
        slots.push(EffectorSlot { slot, effector });
    }
    slots
}

fn find_motion_effectors(manifest: &Manifest, steps: &[EffectorSlot]) -> Option<MotionEffectors> {
    let is_first_attract = steps.first().is_some_and(|first| {
        matches!(
            manifest.effectors[first.effector].params,
            EffectorParams::Attract(_)
        )
    });
    let attract = if is_first_attract {
        steps.first().copied()
    } else {
        None
    };
    let rest = if is_first_attract { &steps[1..] } else { steps };
    match rest {
        [curl] => Some(MotionEffectors {
            attract,
            curl: *curl,
            random: None,
        }),
        [curl, random] => Some(MotionEffectors {
            attract,
            curl: *curl,
            random: Some(*random),
        }),
        _ => None,
    }
}

fn collect_source_datablocks(
    manifest: &Manifest,
    index: &Index,
    cloner: &ClonerDef,
) -> Vec<String> {
    let mut datablocks = Vec::new();
    for &source in cloner.sources.iter().filter_map(|uid| index.nodes.get(uid)) {
        let mut stack = vec![source];
        while let Some(node_index) = stack.pop() {
            let node = &manifest.nodes[node_index];
            match &node.datablock {
                Some(datablock) => datablocks.push(datablock.clone()),
                None if node.kind == "group" || node_index == source => {
                    stack.extend(
                        node.children
                            .iter()
                            .copied()
                            .filter(|&child| child < manifest.nodes.len()),
                    );
                }
                None => {}
            }
        }
    }
    datablocks.sort_unstable();
    datablocks.dedup();
    datablocks
}

pub(crate) fn find_motion_program(
    manifest: &Manifest,
    index: &Index,
    channels: &Channels,
    generator: &str,
    cloner: &ClonerDef,
) -> Option<MotionProgram> {
    let Distribution::Grid(grid) = &cloner.distribution else {
        return None;
    };
    let count: usize = grid.count.iter().map(|&axis| axis as usize).product();
    if count == 0 || count > LIFE_CYCLE_MAX_CLONES {
        return None;
    }
    let generator_target = format!("/generators/{generator}");
    let is_grid_allowed = is_animation_allowed(channels, &generator_target, |path| {
        path.starts_with(GRID_SIZE_PREFIX)
    });
    if !is_grid_allowed {
        return None;
    }
    let steps = resolve_effector_slots(manifest, index, cloner);
    let effectors = find_motion_effectors(manifest, &steps)?;
    let curl_effector = &manifest.effectors[effectors.curl.effector];
    let EffectorParams::Curl(curl_params) = &curl_effector.params else {
        return None;
    };
    let is_curl_static = is_effector_static(curl_effector, channels, |path| {
        ANIMATED_CURL_PARAMS.contains(&path)
    });
    let is_attract_static = effectors
        .attract
        .is_none_or(|slot| is_attract_supported(&manifest.effectors[slot.effector], channels));
    let is_random_static = effectors
        .random
        .is_none_or(|slot| is_random_supported(&manifest.effectors[slot.effector], channels));
    if !(is_curl_static && is_attract_static && is_random_static) {
        return None;
    }
    Some(MotionProgram {
        attract: effectors.attract.map(|slot| slot.effector),
        curl: effectors.curl,
        random: effectors.random,
        path_points: compute_path_points(curl_params),
        datablocks: collect_source_datablocks(manifest, index, cloner),
    })
}
