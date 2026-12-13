use crate::curl::util::{compute_motion_row, trace_motion_paths};
use crate::effector::model::EffectorCache;
use crate::manifest::model::{Curl, Distribution, EffectorParams, Grid};
use crate::math::model::Vec3;
use crate::motion::model::{ModuleMotion, ModuleSlot, MotionInput, MotionState};
use crate::motion::util::{TEXEL_PATH, build_motion_uniforms};
use crate::scene::model::{Context, ModuleOutput};

const TEXEL_FLOATS: usize = 4;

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
            matrix[axis],
            matrix[4 + axis],
            matrix[8 + axis],
            matrix[12 + axis],
        ]);
    }
    for point in &path[..length] {
        table.extend_from_slice(&[point[0], point[1], point[2], 0.0]);
    }
    table.resize(table.len() + (points - length) * TEXEL_FLOATS, 0.0);
    motion.rows += 1;
}

fn write_tables(
    input: &MotionInput,
    grid: &Grid,
    params: &Curl,
    paths: &[Vec<Vec3>],
    revision: u64,
    modules: &mut [ModuleOutput],
) {
    let points = input.program.path_points;
    let width = TEXEL_PATH + points;
    let [columns, rows, _] = grid.count.map(|axis| axis as usize);
    for module in modules.iter_mut() {
        let motion = module.motion.get_or_insert_with(build_empty_module_motion);
        motion.table.clear();
        motion.rows = 0;
        motion.width = width as u32;
        motion.table_revision = revision;
    }
    for (instance, &slot) in input.instances.iter().zip(input.selection) {
        let row = compute_motion_row(params, instance.index as u64);
        let grid_texel = [
            (instance.index % columns) as f32,
            (instance.index / columns % rows) as f32,
            (instance.index / (columns * rows)) as f32,
            row.laps as f32,
        ];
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
            write_module_row(motion, grid_texel, row.birth, slot_entry, path, points);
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
    let EffectorParams::Curl(params) = &ctx.manifest.effectors[program.curl.effector].params else {
        return;
    };
    let paths = trace_motion_paths(
        ctx.noise,
        ctx.workers,
        params,
        input.instances,
        &mut caches.curl,
        program.path_points,
    );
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
    let uniforms = build_motion_uniforms(ctx, input, grid, params);
    for motion in modules
        .iter_mut()
        .filter_map(|module| module.motion.as_mut())
    {
        motion.uniforms.clear();
        motion.uniforms.extend_from_slice(&uniforms);
    }
}
