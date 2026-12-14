use crate::curl::model::{CurlCache, WobbleFields, WobbleKey, WobbleStation};
use crate::curl::util::{
    compute_damping, compute_flow, compute_laps, resolve_align_axis, resolve_drive_timing,
    slerp_identity,
};
use crate::manifest::model::Curl;
use crate::math::model::Vec3;
use crate::math::util::{add, build_quat_from_to, lerp, mul, normalize};
use crate::scene::model::{Context, Instance};
use rayon::prelude::{
    IndexedParallelIterator as _, IntoParallelRefIterator as _, IntoParallelRefMutIterator as _,
    ParallelIterator as _,
};
use std::ops::Mul as _;

const WOBBLE_GAIN: f32 = 0.15;
const PARALLEL_THRESHOLD: usize = 2048;

fn build_wobble_key(params: &Curl, count: usize) -> WobbleKey {
    WobbleKey {
        seed: params.seed,
        roughness_bits: params.roughness.to_bits(),
        scale_bits: params.scale.to_bits(),
        count,
    }
}

fn build_wobble_fields(key: WobbleKey, count: usize) -> WobbleFields {
    let empty_station = WobbleStation {
        first: [0.0; 3],
        second: [0.0; 3],
    };
    WobbleFields {
        key,
        rest: vec![None; count],
        stations: vec![empty_station; count],
    }
}

fn ensure_wobble_fields<'a>(
    cache: &'a mut CurlCache,
    params: &Curl,
    count: usize,
) -> &'a mut WobbleFields {
    let key = build_wobble_key(params, count);
    cache.paths = None;
    let is_valid = matches!(&cache.wobble, Some(existing) if existing.key == key);
    if !is_valid {
        cache.wobble = None;
    }
    cache
        .wobble
        .get_or_insert_with(|| build_wobble_fields(key, count))
}

pub(crate) fn apply_wobble(
    ctx: &Context,
    params: &Curl,
    instances: &mut [Instance],
    weights: &[f32],
    cache: &mut CurlCache,
) {
    let fields = ensure_wobble_fields(cache, params, instances.len());
    let timing = resolve_drive_timing(params, ctx.time);
    let axis = resolve_align_axis(&params.align_axis);
    let damping = compute_damping(params.roughness, params.octaves);
    let gain = WOBBLE_GAIN * params.travel * params.follow * damping;
    let phase = timing.phase as f64;
    let drive_rate = timing.drive_time.as_secs_f64() * params.time_scale as f64 / timing.loop_period;
    let noise = ctx.noise;
    let step = |instance: &mut Instance,
                weight: f32,
                rest: &mut Option<Vec3>,
                station: &mut WobbleStation| {
        if weight == 0.0 {
            return;
        }
        let laps = compute_laps(params, instance.index as u64);
        let progress = (phase + drive_rate * laps as f64).rem_euclid(1.0) as f32;
        let blend = 1.0 - (1.0 - 2.0 * progress).abs();
        let rest_bits = instance.rest.map(f32::to_bits);
        if rest.is_none_or(|cached_rest| cached_rest.map(f32::to_bits) != rest_bits) {
            *station = WobbleStation {
                first: compute_flow(noise, params, params.scale, instance.rest, 0, 1),
                second: compute_flow(noise, params, params.scale, instance.rest, 1, 1),
            };
            *rest = Some(instance.rest);
        }
        let velocity = [
            lerp(station.first[0], station.second[0], blend),
            lerp(station.first[1], station.second[1], blend),
            lerp(station.first[2], station.second[2], blend),
        ];
        instance.position = add(instance.position, mul(velocity, gain * weight));
        if let Some(dir) = (params.align > 0.0).then(|| normalize(velocity)).flatten() {
            let align_weight = params.align.mul(weight).min(1.0);
            instance.rotation = slerp_identity(build_quat_from_to(axis, dir), align_weight)
                * instance.rotation;
        }
    };
    if ctx.workers.count() >= 2 && instances.len() >= PARALLEL_THRESHOLD {
        ctx.workers.run(|| {
            instances
                .par_iter_mut()
                .zip(weights.par_iter())
                .zip(fields.rest.par_iter_mut().zip(fields.stations.par_iter_mut()))
                .for_each(|((instance, &weight), (rest, station))| {
                    step(instance, weight, rest, station);
                });
        });
    } else {
        let cached = fields.rest.iter_mut().zip(fields.stations.iter_mut());
        for ((instance, &weight), (rest, station)) in instances.iter_mut().zip(weights).zip(cached) {
            step(instance, weight, rest, station);
        }
    }
}
