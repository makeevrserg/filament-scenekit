use crate::curl;
use crate::effector::{self, EffectorCache};
use crate::manifest::{ClonerDef, Distribution, Effector, EffectorParams, Grid, Manifest};
use crate::math::{Mat4, Vec3};
use crate::scene::{Context, Index, Instance, ModuleOutput};
use crate::timeline::Channels;

pub const UNIFORM_SLOTS: usize = 19;
pub const SLOT_GRID_SIZE: usize = 0;
pub const SLOT_GRID_COUNT: usize = 1;
pub const SLOT_MODULE_SCALE: usize = 2;
pub const SLOT_ATTRACT: usize = 3;
pub const SLOT_CURL_TIME: usize = 4;
pub const SLOT_CURL_LIFE: usize = 5;
pub const SLOT_CURL_FOLLOW: usize = 6;
pub const SLOT_CURL_AXIS: usize = 7;
pub const SLOT_RANDOM_POSITION: usize = 8;
pub const SLOT_RANDOM_ROTATION: usize = 9;
pub const SLOT_RANDOM_BASE: usize = 10;
pub const SLOT_RANDOM_OCTAVES: usize = 11;
pub const SLOT_RANDOM_OFFSETS: usize = 12;
pub const TEXEL_GRID: usize = 0;
pub const TEXEL_BIRTH: usize = 1;
pub const TEXEL_ORIENTATION: usize = 2;
pub const TEXEL_PATH: usize = 5;
pub const PATH_STEP: f32 = curl::STEP;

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
const TEXEL_FLOATS: usize = 4;

#[derive(Debug, Clone, Default)]
pub struct ModuleMotion {
    pub table: Vec<f32>,
    pub width: u32,
    pub rows: usize,
    pub table_revision: u64,
    pub uniforms: Vec<[f32; 4]>,
}

#[derive(Debug, Clone)]
pub(crate) struct MotionProgram {
    attract: Option<usize>,
    curl: EffectorSlot,
    random: Option<EffectorSlot>,
    path_points: usize,
    pub datablocks: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
struct EffectorSlot {
    slot: usize,
    effector: usize,
}

#[derive(Clone, Default)]
pub(crate) struct MotionState {
    slots: Vec<Vec<(usize, Mat4)>>,
    count: usize,
    revision: u64,
}

pub(crate) struct MotionInput<'a> {
    pub program: &'a MotionProgram,
    pub cloner: &'a ClonerDef,
    pub cloner_world: &'a Mat4,
    pub instances: &'a [Instance],
    pub selection: &'a [usize],
    pub slots: &'a [Vec<(usize, Mat4)>],
}

pub(crate) fn build_program(manifest: &Manifest, index: &Index, channels: &Channels, generator: &str, cloner: &ClonerDef) -> Option<MotionProgram> {
    let Distribution::Grid(grid) = &cloner.distribution else { return None };
    let count: usize = grid.count.iter().map(|&axis| axis as usize).product();
    if count == 0 || count > curl::LIFE_CYCLE_MAX_CLONES {
        return None;
    }
    let generator_target = format!("/generators/{generator}");
    if !is_animation_allowed(channels, &generator_target, |path| path.starts_with(GRID_SIZE_PREFIX)) {
        return None;
    }
    let steps = resolve_effector_slots(manifest, index, cloner);
    let (attract, rest) = match steps.split_first() {
        Some((first, rest)) if matches!(manifest.effectors[first.effector].params, EffectorParams::Attract(_)) => (Some(*first), rest),
        _ => (None, steps.as_slice()),
    };
    let (curl, random) = match rest {
        [curl] => (*curl, None),
        [curl, random] => (*curl, Some(*random)),
        _ => return None,
    };
    let EffectorParams::Curl(curl_params) = &manifest.effectors[curl.effector].params else { return None };
    let is_curl_static = is_effector_static(&manifest.effectors[curl.effector], channels, |path| ANIMATED_CURL_PARAMS.contains(&path));
    let is_attract_static = attract.is_none_or(|slot| is_attract_supported(&manifest.effectors[slot.effector], channels));
    let is_random_static = random.is_none_or(|slot| is_random_supported(&manifest.effectors[slot.effector], channels));
    if !(is_curl_static && is_attract_static && is_random_static) {
        return None;
    }
    Some(MotionProgram {
        attract: attract.map(|slot| slot.effector),
        curl,
        random,
        path_points: curl::compute_path_points(curl_params),
        datablocks: collect_source_datablocks(manifest, index, cloner),
    })
}

pub(crate) fn update_output(
    ctx: &Context,
    input: &MotionInput,
    caches: &mut EffectorCache,
    state: &mut MotionState,
    modules: &mut [ModuleOutput],
) {
    let program = input.program;
    let Distribution::Grid(grid) = &input.cloner.distribution else { return };
    let EffectorParams::Curl(params) = &ctx.manifest.effectors[program.curl.effector].params else { return };
    let paths = curl::trace_motion_paths(ctx.noise, params, input.instances, &mut caches.curl, program.path_points);
    let is_stale = paths.is_changed
        || state.count != input.instances.len()
        || state.slots.as_slice() != input.slots
        || modules.iter().any(|module| module.motion.is_none());
    if is_stale {
        state.revision += 1;
        state.count = input.instances.len();
        state.slots = input.slots.to_vec();
        write_tables(input, grid, params, paths.paths, state.revision, modules);
    }
    let uniforms = build_uniforms(ctx, input, grid, params);
    for motion in modules.iter_mut().filter_map(|module| module.motion.as_mut()) {
        motion.uniforms.clear();
        motion.uniforms.extend_from_slice(&uniforms);
    }
}

impl MotionProgram {
    pub(crate) fn select_curl_slot(&self) -> usize {
        self.curl.slot
    }
}

fn resolve_effector_slots(manifest: &Manifest, index: &Index, cloner: &ClonerDef) -> Vec<EffectorSlot> {
    let mut slots = Vec::new();
    for (slot, reference) in cloner.effectors.iter().enumerate() {
        if !reference.enabled {
            continue;
        }
        let Some(&node) = index.nodes.get(&reference.node) else { continue };
        let Some(&effector) = manifest.nodes[node].effector.as_deref().and_then(|id| index.effectors.get(id)) else { continue };
        slots.push(EffectorSlot { slot, effector });
    }
    slots
}

fn is_attract_supported(effector: &Effector, channels: &Channels) -> bool {
    let EffectorParams::Attract(attract) = &effector.params else { return false };
    attract.spread == 0.0 && is_effector_static(effector, channels, |path| path == "params/strength" || path.starts_with("params/point"))
}

fn is_random_supported(effector: &Effector, channels: &Channels) -> bool {
    matches!(effector.params, EffectorParams::Random(_)) && is_effector_static(effector, channels, |path| path.starts_with(PARAMS_PREFIX))
}

fn is_effector_static(effector: &Effector, channels: &Channels, is_animatable: impl Fn(&str) -> bool) -> bool {
    let has_fields = effector.fields.iter().any(|field| field.enabled);
    !has_fields && is_animation_allowed(channels, &format!("/effectors/{}", effector.id), is_animatable)
}

fn is_animation_allowed(channels: &Channels, target: &str, is_animatable: impl Fn(&str) -> bool) -> bool {
    channels.keys.iter().filter(|(channel_target, _)| channel_target == target).all(|(_, path)| is_animatable(path))
}

fn collect_source_datablocks(manifest: &Manifest, index: &Index, cloner: &ClonerDef) -> Vec<String> {
    let mut datablocks = Vec::new();
    for &source in cloner.sources.iter().filter_map(|uid| index.nodes.get(uid)) {
        let mut stack = vec![source];
        while let Some(node_index) = stack.pop() {
            let node = &manifest.nodes[node_index];
            match &node.datablock {
                Some(datablock) => datablocks.push(datablock.clone()),
                None if node.kind == "group" || node_index == source => {
                    stack.extend(node.children.iter().copied().filter(|&child| child < manifest.nodes.len()));
                }
                None => {}
            }
        }
    }
    datablocks.sort_unstable();
    datablocks.dedup();
    datablocks
}

fn write_tables(input: &MotionInput, grid: &Grid, params: &crate::manifest::Curl, paths: &[Vec<Vec3>], revision: u64, modules: &mut [ModuleOutput]) {
    let points = input.program.path_points;
    let width = TEXEL_PATH + points;
    let [columns, rows, _] = grid.count.map(|axis| axis as usize);
    for module in modules.iter_mut() {
        let motion = module.motion.get_or_insert_with(ModuleMotion::default);
        motion.table.clear();
        motion.rows = 0;
        motion.width = width as u32;
        motion.table_revision = revision;
    }
    for (it, &slot) in input.instances.iter().zip(input.selection) {
        let row = curl::compute_motion_row(params, it.index as u64);
        let grid_texel = [
            (it.index % columns) as f32,
            (it.index / columns % rows) as f32,
            (it.index / (columns * rows)) as f32,
            row.laps as f32,
        ];
        let path = paths.get(it.index).map(Vec::as_slice).unwrap_or_default();
        let length = path.len().min(points);
        for (module, orientation) in input.slots.get(slot).into_iter().flatten() {
            let Some(motion) = modules.get_mut(*module).and_then(|output| output.motion.as_mut()) else { continue };
            let table = &mut motion.table;
            table.extend_from_slice(&grid_texel);
            table.extend_from_slice(&[row.birth, length as f32, 0.0, 0.0]);
            for axis in 0..3 {
                let m = &orientation.0;
                table.extend_from_slice(&[m[axis], m[4 + axis], m[8 + axis], m[12 + axis]]);
            }
            for point in &path[..length] {
                table.extend_from_slice(&[point[0], point[1], point[2], 0.0]);
            }
            table.resize(table.len() + (points - length) * TEXEL_FLOATS, 0.0);
            motion.rows += 1;
        }
    }
}

fn build_uniforms(ctx: &Context, input: &MotionInput, grid: &Grid, params: &crate::manifest::Curl) -> [[f32; 4]; UNIFORM_SLOTS] {
    let program = input.program;
    let mut uniforms = [[0.0; 4]; UNIFORM_SLOTS];
    uniforms[SLOT_GRID_SIZE] = [grid.size[0], grid.size[1], grid.size[2], 0.0];
    uniforms[SLOT_GRID_COUNT] = [grid.count[0] as f32, grid.count[1] as f32, grid.count[2] as f32, 0.0];
    uniforms[SLOT_MODULE_SCALE] = [1.0, 1.0, 1.0, 0.0];
    if let Some(EffectorParams::Attract(attract)) = program.attract.map(|effector| &ctx.manifest.effectors[effector].params) {
        let to_cloner = input.cloner_world.inverse_affine();
        let target = effector::target_point(ctx, attract.target.as_deref(), attract.point, &to_cloner);
        uniforms[SLOT_ATTRACT] = [target[0], target[1], target[2], attract.strength.min(1.0)];
    }
    let frame = curl::compute_curl_frame(ctx, params);
    let axis = curl::align_axis(&params.align_axis);
    let looping = if params.mode == "loop" { 1.0 } else { 0.0 };
    uniforms[SLOT_CURL_TIME] = [frame.lap_time, frame.phase, params.birth_spread, frame.intro];
    uniforms[SLOT_CURL_LIFE] = [params.life, params.fade_in, params.fade_out, params.travel];
    uniforms[SLOT_CURL_FOLLOW] = [params.follow, params.align, looping, 0.0];
    uniforms[SLOT_CURL_AXIS] = [axis[0], axis[1], axis[2], 0.0];
    if let Some(slot) = program.random
        && let EffectorParams::Random(random) = &ctx.manifest.effectors[slot.effector].params
    {
        let plain = &random.plain;
        let frame = effector::compute_random_frame(random, slot.slot);
        uniforms[SLOT_RANDOM_POSITION] = [plain.position[0], plain.position[1], plain.position[2], plain.strength];
        uniforms[SLOT_RANDOM_ROTATION] = [plain.rotation[0], plain.rotation[1], plain.rotation[2], plain.scale];
        uniforms[SLOT_RANDOM_BASE] = [frame.lane_shift[0], frame.lane_shift[1], frame.lane_shift[2], frame.inverse_scale];
        uniforms[SLOT_RANDOM_OCTAVES] = [random.noise.octaves as f32, 0.0, 0.0, 0.0];
        for (slot, offset) in uniforms[SLOT_RANDOM_OFFSETS..].iter_mut().zip(frame.offsets) {
            *slot = [offset[0], offset[1], offset[2], 0.0];
        }
    }
    uniforms
}
