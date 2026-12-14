use crate::curl::util::{apply_curl, build_empty_curl_cache};
use crate::effector::model::EffectorCache;
use crate::effector::util::{apply_plain_transform, apply_random_effector};
use crate::field::model::FieldStack;
use crate::field::util::build_field_stack;
use crate::manifest::model::{Attract, Effector, EffectorParams, PushApart};
use crate::math::model::{Mat4, Vec3};
use crate::math::util::{add, mul, normalize, sub};
use crate::noise::util::hash01;
use crate::scene::model::{Context, Instance};
use rayon::prelude::{
    IndexedParallelIterator as _, IntoParallelRefIterator as _, IntoParallelRefMutIterator as _,
    ParallelExtend as _, ParallelIterator as _,
};

const PARALLEL_THRESHOLD: usize = 2048;

fn apply_attract_one(instance: &mut Instance, attract: &Attract, target: Vec3, weight: f32) {
    let strength = attract.strength * weight;
    let factor = if attract.spread > 0.0 && strength > 0.0 && strength < 1.0 {
        let random_val = hash01(0x5eed, instance.index as u64, 0xa77);
        if attract.spread >= 1.0 {
            if random_val < strength { 1.0 } else { 0.0 }
        } else {
            let jittered = strength + attract.spread * 1.2 * (2.0 * random_val - 1.0);
            jittered.clamp(0.0, 1.0)
        }
    } else {
        strength.min(1.0)
    };
    instance.position = add(
        instance.position,
        mul(sub(target, instance.position), factor),
    );
}

fn apply_push_one(instance: &mut Instance, push: &PushApart, target: Vec3, weight: f32) {
    if let Some(dir) = normalize(sub(instance.position, target)) {
        instance.position = add(
            instance.position,
            mul(dir, push.strength * push.distance * weight),
        );
    }
}

fn for_each_weighted(
    ctx: &Context,
    instances: &mut [Instance],
    weights: &[f32],
    op: impl Fn(&mut Instance, f32) + Sync,
) {
    if ctx.workers.count() >= 2 && instances.len() >= PARALLEL_THRESHOLD {
        ctx.workers.run(|| {
            instances
                .par_iter_mut()
                .zip(weights.par_iter())
                .for_each(|(instance, &weight)| op(instance, weight));
        });
    } else {
        for (instance, &weight) in instances.iter_mut().zip(weights.iter()) {
            op(instance, weight);
        }
    }
}

pub(crate) fn build_empty_effector_cache() -> EffectorCache {
    EffectorCache {
        curl: build_empty_curl_cache(),
        random_key: None,
        random: Vec::new(),
        weights: Vec::new(),
    }
}

pub(crate) fn resolve_target_point(
    ctx: &Context,
    target: Option<&str>,
    point: Vec3,
    to_cloner: &Mat4,
) -> Vec3 {
    target
        .and_then(|uid| ctx.find_node_index(uid))
        .map(|node| to_cloner.transform_point(ctx.worlds[node].extract_translation()))
        .unwrap_or(point)
}

fn fill_effector_weights(
    ctx: &Context,
    fields: &FieldStack<'_>,
    cloner_world: &Mat4,
    instances: &[Instance],
    weights: &mut Vec<f32>,
) -> bool {
    let is_unit_weights = fields.layers.is_empty();
    weights.clear();
    if is_unit_weights {
        weights.resize(instances.len(), 1.0);
        return true;
    }
    let time_secs = ctx.time.as_secs_f64();
    let noise = ctx.noise;
    if ctx.workers.count() >= 2 && instances.len() >= PARALLEL_THRESHOLD {
        ctx.workers.run(|| {
            weights.par_extend(instances.par_iter().map(|instance| {
                fields.compute_weight(
                    noise,
                    time_secs,
                    cloner_world.transform_point(instance.position),
                    instance.index,
                )
            }));
        });
    } else {
        weights.extend(instances.iter().map(|instance| {
            fields.compute_weight(
                noise,
                time_secs,
                cloner_world.transform_point(instance.position),
                instance.index,
            )
        }));
    }
    false
}

pub(crate) fn apply_effector(
    ctx: &Context,
    effector: &Effector,
    cloner_world: &Mat4,
    instances: &mut [Instance],
    cache: &mut EffectorCache,
    lane: usize,
) {
    let fields = build_field_stack(ctx, effector);
    let EffectorCache {
        curl,
        random_key,
        random: samples,
        weights,
    } = cache;
    let is_unit_weights = fill_effector_weights(ctx, &fields, cloner_world, instances, weights);
    match &effector.params {
        EffectorParams::Plain(plain) => {
            for_each_weighted(ctx, instances, weights, |instance, weight| {
                apply_plain_transform(instance, plain, weight, [1.0; 3], [1.0; 3], 1.0);
            });
        }
        EffectorParams::Random(random) => {
            apply_random_effector(
                ctx,
                random,
                instances,
                weights,
                is_unit_weights,
                random_key,
                samples,
                lane,
            );
        }
        EffectorParams::Attract(attract) => {
            let to_cloner = cloner_world.invert_affine();
            let target_uid = attract.target.as_deref();
            let target = resolve_target_point(ctx, target_uid, attract.point, &to_cloner);
            for_each_weighted(ctx, instances, weights, |instance, weight| {
                apply_attract_one(instance, attract, target, weight);
            });
        }
        EffectorParams::PushApart(push) => {
            let to_cloner = cloner_world.invert_affine();
            let target = resolve_target_point(ctx, push.target.as_deref(), push.point, &to_cloner);
            for_each_weighted(ctx, instances, weights, |instance, weight| {
                apply_push_one(instance, push, target, weight);
            });
        }
        EffectorParams::Curl(params) => apply_curl(ctx, params, instances, weights, curl),
        EffectorParams::Unsupported => {}
    }
}
