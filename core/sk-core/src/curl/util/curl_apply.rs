use crate::curl::model::{CurlCache, CurlMotion, CurlPaths, DriveTiming};
use crate::curl::util::{
    LIFE_CYCLE_MAX_CLONES, STEP, apply_wobble, compute_intro, compute_laps, compute_ramp,
    ensure_curl_paths, resolve_align_axis, resolve_drive_timing, sample_path, slerp_identity,
};
use crate::manifest::model::Curl;
use crate::math::util::{add, build_quat_from_to, lerp, mul, sub};
use crate::noise::util::hash01;
use crate::scene::model::{Context, Instance};
use std::ops::{Div as _, Mul as _};

fn compute_instance_motion(
    params: &Curl,
    timing: DriveTiming,
    intro: f32,
    steps: usize,
    index: usize,
) -> CurlMotion {
    let instance_id = index as u64;
    let laps = compute_laps(params, instance_id);
    let birth = params.birth_spread * hash01(params.seed, instance_id, 1);
    let drive_seconds = timing.drive_time.as_secs_f64();
    let cycle = (timing.phase + birth) as f64
        + drive_seconds * params.time_scale as f64 * laps as f64 / timing.loop_period;
    let progress = cycle.rem_euclid(1.0) as f32;
    let is_looping = params.mode == "loop";
    let is_alive = is_looping || (params.life > 0.0 && progress < params.life);
    if !is_alive {
        return CurlMotion {
            fade: 0.0,
            arc: 0.0,
            points: 0,
        };
    }
    let fade = if is_looping {
        1.0
    } else {
        let age = progress / params.life;
        compute_ramp(age, params.fade_in) * compute_ramp(1.0 - age, params.fade_out)
    };
    let arc = if is_looping {
        let wave = 1.0 - std::f32::consts::TAU.mul(progress).cos();
        params.travel * params.life * wave / 4.0
    } else {
        params.travel * progress
    };
    let needed = if arc > 0.0 {
        arc.div(STEP).floor() as usize + 2
    } else {
        2
    };
    let is_drawn = intro > 0.0 && fade > 0.0;
    CurlMotion {
        fade,
        arc,
        points: if is_drawn { needed.min(steps + 1) } else { 0 },
    }
}

fn apply_traced_instances(
    instances: &mut [Instance],
    weights: &[f32],
    built: &CurlPaths,
    params: &Curl,
    intro: f32,
    steps: usize,
) {
    let axis = resolve_align_axis(&params.align_axis);
    let traced = built.paths.iter().zip(&built.motions);
    for ((instance, &weight), (path, motion)) in instances.iter_mut().zip(weights).zip(traced) {
        let Some(motion) = motion else { continue };
        instance.scale = mul(instance.scale, lerp(1.0, motion.fade, weight) * intro);
        if motion.points == 0 {
            continue;
        }
        let sample = sample_path(&path[..path.len().min(steps + 1)], motion.arc);
        let offset = mul(sub(sample.point, instance.rest), params.follow * weight);
        instance.position = add(instance.position, offset);
        if let Some(dir) = sample.tangent.filter(|_| params.align > 0.0) {
            let align_weight = params.align.mul(weight).min(1.0);
            let align_quat = slerp_identity(build_quat_from_to(axis, dir), align_weight);
            instance.rotation = align_quat * instance.rotation;
        }
    }
}

pub(crate) fn build_empty_curl_cache() -> CurlCache {
    CurlCache {
        paths: None,
        wobble: None,
    }
}

pub(crate) fn apply_curl(
    ctx: &Context,
    params: &Curl,
    instances: &mut [Instance],
    weights: &[f32],
    cache: &mut CurlCache,
) {
    if instances.len() > LIFE_CYCLE_MAX_CLONES {
        apply_wobble(ctx, params, instances, weights, cache);
        return;
    }
    let steps = params.travel.abs().div(STEP).ceil() as usize;
    let resolved = ensure_curl_paths(cache, params, instances);
    let built = resolved.paths;
    built.refresh(params.scale, instances);
    let elapsed = ctx.time;
    let intro = compute_intro(elapsed);
    let timing = resolve_drive_timing(params, elapsed);
    built.motions.clear();
    built
        .motions
        .extend(instances.iter().zip(weights).map(|(instance, &weight)| {
            (weight != 0.0)
                .then(|| compute_instance_motion(params, timing, intro, steps, instance.index))
        }));
    built.trace(ctx.noise, params, ctx.workers);
    apply_traced_instances(instances, weights, built, params, intro, steps);
}
