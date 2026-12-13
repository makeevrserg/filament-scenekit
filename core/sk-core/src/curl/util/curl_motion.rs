use crate::curl::model::{CurlCache, CurlFrame, CurlMotion, MotionPaths, MotionRow};
use crate::curl::util::{
    STEP, compute_intro, compute_laps, ensure_curl_paths, resolve_drive_timing,
};
use crate::manifest::model::Curl;
use crate::noise::api::Noise;
use crate::noise::util::hash01;
use crate::parallel::model::WorkerPool;
use crate::scene::model::{Context, Instance};
use std::ops::{Div as _, Mul as _};

pub(crate) fn compute_curl_frame(ctx: &Context, params: &Curl) -> CurlFrame {
    let elapsed = ctx.time;
    let timing = resolve_drive_timing(params, elapsed);
    let cycles = timing.drive_time.as_secs_f64() * params.time_scale as f64 / timing.loop_period;
    CurlFrame {
        lap_time: cycles.rem_euclid(1.0) as f32,
        phase: timing.phase,
        intro: compute_intro(elapsed),
    }
}

pub(crate) fn compute_motion_row(params: &Curl, index: u64) -> MotionRow {
    MotionRow {
        laps: compute_laps(params, index),
        birth: hash01(params.seed, index, 1),
    }
}

pub(crate) fn compute_path_points(params: &Curl) -> usize {
    let steps = params.travel.abs().div(STEP).ceil() as usize;
    let max_arc = params.travel.mul(params.life).abs();
    let reach = max_arc.div(STEP).floor() as usize + 3;
    reach.min(steps + 1).max(2)
}

pub(crate) fn trace_motion_paths<'a>(
    noise: &impl Noise,
    workers: &WorkerPool,
    params: &Curl,
    instances: &[Instance],
    cache: &'a mut CurlCache,
    points: usize,
) -> MotionPaths<'a> {
    let resolved = ensure_curl_paths(cache, params, instances);
    let built = resolved.paths;
    let is_refreshed = built.refresh(params.scale, instances);
    let is_short = built
        .paths
        .iter()
        .zip(&built.ended)
        .any(|(path, &ended)| !ended && path.len() < points);
    if is_short {
        built.motions.clear();
        built.motions.resize(
            built.paths.len(),
            Some(CurlMotion {
                fade: 1.0,
                arc: 0.0,
                points,
            }),
        );
        built.trace(noise, params, workers);
    }
    MotionPaths {
        paths: &built.paths,
        is_changed: resolved.is_rebuilt || is_refreshed || is_short,
    }
}
