use crate::curl::util::{STEP, compute_curl_frame, resolve_align_axis};
use crate::effector::util::{compute_random_frame, resolve_target_point};
use crate::manifest::model::{Curl, EffectorParams, Grid};
use crate::motion::model::MotionInput;
use crate::scene::model::Context;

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
pub const PATH_STEP: f32 = STEP;

fn write_attract_uniform(ctx: &Context, input: &MotionInput, uniforms: &mut [[f32; 4]]) {
    let Some(effector_index) = input.program.attract else {
        return;
    };
    let EffectorParams::Attract(attract) = &ctx.manifest.effectors[effector_index].params else {
        return;
    };
    let to_cloner = input.cloner_world.invert_affine();
    let target = resolve_target_point(ctx, attract.target.as_deref(), attract.point, &to_cloner);
    uniforms[SLOT_ATTRACT] = [target[0], target[1], target[2], attract.strength.min(1.0)];
}

fn write_curl_uniforms(ctx: &Context, params: &Curl, uniforms: &mut [[f32; 4]]) {
    let frame = compute_curl_frame(ctx, params);
    let axis = resolve_align_axis(&params.align_axis);
    let looping = if params.mode == "loop" { 1.0 } else { 0.0 };
    uniforms[SLOT_CURL_TIME] = [
        frame.lap_time,
        frame.phase,
        params.birth_spread,
        frame.intro,
    ];
    uniforms[SLOT_CURL_LIFE] = [params.life, params.fade_in, params.fade_out, params.travel];
    uniforms[SLOT_CURL_FOLLOW] = [params.follow, params.align, looping, 0.0];
    uniforms[SLOT_CURL_AXIS] = [axis[0], axis[1], axis[2], 0.0];
}

fn write_random_uniforms(ctx: &Context, input: &MotionInput, uniforms: &mut [[f32; 4]]) {
    let Some(slot) = input.program.random else {
        return;
    };
    let EffectorParams::Random(random) = &ctx.manifest.effectors[slot.effector].params else {
        return;
    };
    let plain = &random.plain;
    let frame = compute_random_frame(random, slot.slot);
    uniforms[SLOT_RANDOM_POSITION] = [
        plain.position[0],
        plain.position[1],
        plain.position[2],
        plain.strength,
    ];
    uniforms[SLOT_RANDOM_ROTATION] = [
        plain.rotation[0],
        plain.rotation[1],
        plain.rotation[2],
        plain.scale,
    ];
    uniforms[SLOT_RANDOM_BASE] = [
        frame.lane_shift[0],
        frame.lane_shift[1],
        frame.lane_shift[2],
        frame.inverse_scale,
    ];
    uniforms[SLOT_RANDOM_OCTAVES] = [random.noise.octaves as f32, 0.0, 0.0, 0.0];
    for (target_slot, offset) in uniforms[SLOT_RANDOM_OFFSETS..]
        .iter_mut()
        .zip(frame.offsets)
    {
        *target_slot = [offset[0], offset[1], offset[2], 0.0];
    }
}

pub(crate) fn build_motion_uniforms(
    ctx: &Context,
    input: &MotionInput,
    grid: &Grid,
    params: Option<&Curl>,
) -> [[f32; 4]; UNIFORM_SLOTS] {
    let mut uniforms = [[0.0; 4]; UNIFORM_SLOTS];
    uniforms[SLOT_GRID_SIZE] = [grid.size[0], grid.size[1], grid.size[2], 0.0];
    uniforms[SLOT_GRID_COUNT] = [
        grid.count[0] as f32,
        grid.count[1] as f32,
        grid.count[2] as f32,
        0.0,
    ];
    uniforms[SLOT_MODULE_SCALE] = [1.0, 1.0, 1.0, 0.0];
    write_attract_uniform(ctx, input, &mut uniforms);
    match params {
        Some(curl) => write_curl_uniforms(ctx, curl, &mut uniforms),
        None => uniforms[SLOT_CURL_FOLLOW] = [0.0, 0.0, 0.0, 1.0],
    }
    write_random_uniforms(ctx, input, &mut uniforms);
    uniforms
}
