use crate::curl::util::{compute_motion_row, trace_motion_paths};
use crate::effector::model::EffectorCache;
use crate::effector::util::compute_random_frame;
use crate::manifest::model::{Curl, Distribution, EffectorParams, Grid};
use crate::math::model::Vec3;
use crate::math::util::{add, mul};
use crate::motion::model::{ModuleMotion, ModuleSlot, MotionInput, MotionState};
use crate::motion::util::{TEXEL_PATH, build_motion_uniforms};
use crate::noise::util::compute_fbm;
use crate::scene::model::{Context, ModuleOutput};

const TEXEL_FLOATS: usize = 4;
const SCALE_CHANNEL: usize = 6;

fn build_empty_module_motion() -> ModuleMotion {
    ModuleMotion {
        table: Vec::new(),
        width: 0,
        rows: 0,
        table_revision: 0,
        uniforms: Vec::new(),
    }
}

fn write_module_row(
    motion: &mut ModuleMotion,
    grid_texel: [f32; 4],
    birth: f32,
    slot_entry: &ModuleSlot,
    pre_scale: f32,
    path: &[Vec3],
    points: usize,
) {
    let length = path.len().min(points);
    let table = &mut motion.table;
    table.extend_from_slice(&grid_texel);
    table.extend_from_slice(&[birth, length as f32, 0.0, 0.0]);
    let matrix = &slot_entry.orientation.0;
    for axis in 0..3 {
        table.extend_from_slice(&[
            matrix[axis] * pre_scale,
            matrix[4 + axis] * pre_scale,
            matrix[8 + axis] * pre_scale,
            matrix[12 + axis] * pre_scale,
        ]);
    }
    for point in &path[..length] {
        table.extend_from_slice(&[point[0], point[1], point[2], 0.0]);
    }
    table.resize(table.len() + (points - length) * TEXEL_FLOATS, 0.0);
    motion.rows += 1;
}

fn compute_pre_scales(ctx: &Context, input: &MotionInput) -> Vec<f32> {
    let count = input.instances.len();
    let Some(pre_slot) = input.program.pre_random else {
        return vec![1.0; count];
    };
    let EffectorParams::Random(random) = &ctx.manifest.effectors[pre_slot.effector].params else {
        return vec![1.0; count];
    };
    let strength = random.plain.strength;
    let scale = random.plain.scale;
    if strength == 0.0 || scale == 0.0 {
        return vec![1.0; count];
    }
    let frame = compute_random_frame(random, pre_slot.slot);
    let octaves = random.noise.octaves;
    let offset = frame.offsets[SCALE_CHANNEL];
    input
        .instances
        .iter()
        .map(|instance| {
            let base = add(mul(instance.position, frame.inverse_scale), frame.lane_shift);
            let sample = compute_fbm(ctx.noise, add(base, offset), octaves, 2.0, 0.5);
            (1.0 + scale * sample * strength).max(0.0)
        })
        .collect()
}

fn write_tables(
    input: &MotionInput,
    grid: &Grid,
    params: Option<&Curl>,
    paths: &[Vec<Vec3>],
    pre_scales: &[f32],
    revision: u64,
    modules: &mut [ModuleOutput],
) {
    let points = input.program.path_points;
    let width = TEXEL_PATH + points;
    let [columns, rows, _] = grid.count.map(|axis| axis as usize);
    let estimate = input.instances.len() / modules.len().max(1);
    let reserve_floats = estimate * width * TEXEL_FLOATS;
    for module in modules.iter_mut() {
        let motion = module.motion.get_or_insert_with(build_empty_module_motion);
        motion.table.clear();
        motion.table.reserve(reserve_floats);
        motion.rows = 0;
        motion.width = width as u32;
        motion.table_revision = revision;
    }
    for (instance, &slot) in input.instances.iter().zip(input.selection) {
        let (laps, birth) = params.map_or((0.0, 0.0), |curl| {
            let row = compute_motion_row(curl, instance.index as u64);
            (row.laps as f32, row.birth)
        });
        let grid_texel = [
            (instance.index % columns) as f32,
            (instance.index / columns % rows) as f32,
            (instance.index / (columns * rows)) as f32,
            laps,
        ];
        let pre_scale = pre_scales.get(instance.index).copied().unwrap_or(1.0);
        let path = paths
            .get(instance.index)
            .map(Vec::as_slice)
            .unwrap_or_default();
        for slot_entry in input.slots.get(slot).into_iter().flatten() {
            let Some(motion) = modules
                .get_mut(slot_entry.module)
                .and_then(|output| output.motion.as_mut())
            else {
                continue;
            };
            write_module_row(
                motion,
                grid_texel,
                birth,
                slot_entry,
                pre_scale,
                path,
                points,
            );
        }
    }
}

pub(crate) fn build_empty_motion_state() -> MotionState {
    MotionState {
        slots: Vec::new(),
        count: 0,
        revision: 0,
    }
}

pub(crate) fn try_update_motion_uniforms(
    ctx: &Context,
    input: &MotionInput,
    caches: &EffectorCache,
    state: &MotionState,
    modules: &mut [ModuleOutput],
) -> bool {
    let Distribution::Grid(grid) = &input.cloner.distribution else {
        return false;
    };
    let count: usize = grid.count.iter().map(|&axis| axis as usize).product();
    let is_table_ready = state.revision > 0
        && state.count == count
        && state.slots.as_slice() == input.slots
        && !modules.is_empty()
        && modules.iter().all(|module| module.motion.is_some());
    if !is_table_ready {
        return false;
    }
    let curl_params = match input.program.curl {
        Some(curl_slot) => {
            let EffectorParams::Curl(params) = &ctx.manifest.effectors[curl_slot.effector].params
            else {
                return false;
            };
            let is_curl_ready = caches.curl.paths.as_ref().is_some_and(|paths| {
                paths.is_ready_for_motion(params, count, input.program.path_points)
            });
            if !is_curl_ready {
                return false;
            }
            Some(params)
        }
        None => None,
    };
    let uniforms = build_motion_uniforms(ctx, input, grid, curl_params);
    for motion in modules
        .iter_mut()
        .filter_map(|module| module.motion.as_mut())
    {
        motion.uniforms.clear();
        motion.uniforms.extend_from_slice(&uniforms);
    }
    true
}

pub(crate) fn update_motion_output(
    ctx: &Context,
    input: &MotionInput,
    caches: &mut EffectorCache,
    state: &mut MotionState,
    modules: &mut [ModuleOutput],
) {
    let program = input.program;
    let Distribution::Grid(grid) = &input.cloner.distribution else {
        return;
    };
    let curl_params = match program.curl {
        Some(curl_slot) => {
            let EffectorParams::Curl(params) = &ctx.manifest.effectors[curl_slot.effector].params
            else {
                return;
            };
            Some(params)
        }
        None => None,
    };
    let (paths_changed, paths_slice) = match curl_params {
        Some(params) => {
            let traced = trace_motion_paths(
                ctx.noise,
                ctx.workers,
                params,
                input.instances,
                &mut caches.curl,
                program.path_points,
            );
            (traced.is_changed, traced.paths)
        }
        None => (false, [].as_slice()),
    };
    let is_stale = paths_changed
        || state.count != input.instances.len()
        || state.slots.as_slice() != input.slots
        || modules.iter().any(|module| module.motion.is_none());
    if is_stale {
        state.revision += 1;
        state.count = input.instances.len();
        state.slots = input.slots.to_vec();
        let pre_scales = compute_pre_scales(ctx, input);
        write_tables(
            input,
            grid,
            curl_params,
            paths_slice,
            &pre_scales,
            state.revision,
            modules,
        );
    }
    let uniforms = build_motion_uniforms(ctx, input, grid, curl_params);
    for motion in modules
        .iter_mut()
        .filter_map(|module| module.motion.as_mut())
    {
        motion.uniforms.clear();
        motion.uniforms.extend_from_slice(&uniforms);
    }
}
