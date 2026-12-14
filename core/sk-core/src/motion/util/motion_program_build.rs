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
const RANDOM_MOTION_MIN_CLONES: usize = 256;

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

fn is_static_scale_random(effector: &Effector, channels: &Channels) -> bool {
    let EffectorParams::Random(random) = &effector.params else {
        return false;
    };
    let is_scale_only = random.plain.position == [0.0; 3] && random.plain.rotation == [0.0; 3];
    is_scale_only && is_effector_static(effector, channels, |_| false)
}

fn is_curl_slot(manifest: &Manifest, slot: EffectorSlot) -> bool {
    matches!(manifest.effectors[slot.effector].params, EffectorParams::Curl(_))
}

fn is_random_slot(manifest: &Manifest, slot: EffectorSlot) -> bool {
    matches!(
        manifest.effectors[slot.effector].params,
        EffectorParams::Random(_)
    )
}

fn find_motion_effectors(manifest: &Manifest, steps: &[EffectorSlot]) -> Option<MotionEffectors> {
    let is_first_attract = steps.first().is_some_and(|first| {
        matches!(
            manifest.effectors[first.effector].params,
            EffectorParams::Attract(_)
        )
    });
    let attract = is_first_attract.then(|| steps[0]);
    let rest = if is_first_attract { &steps[1..] } else { steps };
    let (curl, pre_random, random) = match rest {
        [first] if is_curl_slot(manifest, *first) => (Some(*first), None, None),
        [first, second] if is_curl_slot(manifest, *first) && is_random_slot(manifest, *second) => {
            (Some(*first), None, Some(*second))
        }
        [first] if is_random_slot(manifest, *first) => (None, None, Some(*first)),
        [first, second]
            if is_random_slot(manifest, *first) && is_random_slot(manifest, *second) =>
        {
            (None, Some(*first), Some(*second))
        }
        _ => return None,
    };
    Some(MotionEffectors {
        attract,
        curl,
        pre_random,
        random,
    })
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

fn resolve_path_points(
    manifest: &Manifest,
    channels: &Channels,
    generator_target: &str,
    count: usize,
    effectors: MotionEffectors,
) -> Option<usize> {
    if let Some(curl_slot) = effectors.curl {
        let curl_effector = &manifest.effectors[curl_slot.effector];
        let EffectorParams::Curl(curl_params) = &curl_effector.params else {
            return None;
        };
        let is_curl_static = is_effector_static(curl_effector, channels, |path| {
            ANIMATED_CURL_PARAMS.contains(&path)
        });
        return is_curl_static.then(|| compute_path_points(curl_params));
    }
    if count < RANDOM_MOTION_MIN_CLONES {
        return None;
    }
    if let Some(pre_slot) = effectors.pre_random {
        let is_pre_static =
            is_static_scale_random(&manifest.effectors[pre_slot.effector], channels);
        let is_grid_static = effectors.attract.is_none()
            && is_animation_allowed(channels, generator_target, |_| false);
        if !(is_pre_static && is_grid_static) {
            return None;
        }
    }
    Some(0)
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
    let path_points = resolve_path_points(manifest, channels, &generator_target, count, effectors)?;
    let is_attract_static = effectors
        .attract
        .is_none_or(|slot| is_attract_supported(&manifest.effectors[slot.effector], channels));
    let is_random_static = effectors
        .random
        .is_none_or(|slot| is_random_supported(&manifest.effectors[slot.effector], channels));
    if !(is_attract_static && is_random_static) {
        return None;
    }
    Some(MotionProgram {
        attract: effectors.attract.map(|slot| slot.effector),
        curl: effectors.curl,
        pre_random: effectors.pre_random,
        random: effectors.random,
        path_points,
        datablocks: collect_source_datablocks(manifest, index, cloner),
    })
}
