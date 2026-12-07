use crate::curl::{self, CurlPaths};
use crate::field::FieldStack;
use crate::manifest::{Attract, Effector, EffectorParams, Plain, PushApart, Random, RandomNoise};
use crate::math::{Mat4, Vec3, add, mul, mul_each, normalize, sub};
use crate::noise::{Noise, fbm, hash01};
use crate::scene::{Context, Instance};

pub(crate) fn apply(
    ctx: &Context,
    effector: &Effector,
    cloner_world: &Mat4,
    instances: &mut [Instance],
    cache: &mut EffectorCache,
    lane: usize,
) {
    let fields = FieldStack::new(ctx, effector);
    let weights: Vec<f32> = instances
        .iter()
        .map(|it| fields.weight(ctx.noise, ctx.time, cloner_world.transform_point(it.position), it.index))
        .collect();
    let to_cloner = cloner_world.inverse_affine();
    match &effector.params {
        EffectorParams::Plain(plain) => {
            for (it, w) in instances.iter_mut().zip(weights) {
                transform(it, plain, w, [1.0; 3], [1.0; 3], 1.0);
            }
        }
        EffectorParams::Random(random) => {
            let mask = channel_mask(&random.plain);
            let key = random_key(&random.noise, mask);
            let samples = &mut cache.random;
            if cache.random_key != Some(key) || samples.len() != instances.len() {
                samples.clear();
                samples.resize(instances.len(), None);
                cache.random_key = Some(key);
            }
            for ((it, w), slot) in instances.iter_mut().zip(weights).zip(samples.iter_mut()) {
                if random.plain.strength * w == 0.0 {
                    continue;
                }
                let n = match *slot {
                    Some((at, n)) if at == it.position => n,
                    _ => {
                        let n = RandomSample::at(ctx.noise, random, it.position, mask, lane);
                        *slot = Some((it.position, n));
                        n
                    }
                };
                transform(it, &random.plain, w, n.position, n.rotation, n.scale);
            }
        }
        EffectorParams::Attract(attract) => {
            let target = target_point(ctx, attract.target.as_deref(), attract.point, &to_cloner);
            for (it, w) in instances.iter_mut().zip(weights) {
                attract_one(it, attract, target, w);
            }
        }
        EffectorParams::PushApart(push) => {
            let target = target_point(ctx, push.target.as_deref(), push.point, &to_cloner);
            for (it, w) in instances.iter_mut().zip(weights) {
                push_one(it, push, target, w);
            }
        }
        EffectorParams::Curl(params) => curl::apply(ctx, params, instances, &weights, &mut cache.curl),
        EffectorParams::Unsupported => {}
    }
}

fn transform(it: &mut Instance, plain: &Plain, w: f32, np: Vec3, nr: Vec3, ns: f32) {
    let k = plain.strength * w;
    it.position = add(it.position, mul(mul_each(plain.position, np), k));
    it.euler = add(it.euler, mul(mul_each(plain.rotation, nr), k));
    it.scale = mul(it.scale, (1.0 + plain.scale * ns * k).max(0.0));
}

#[derive(Default)]
pub(crate) struct EffectorCache {
    curl: Option<CurlPaths>,
    random_key: Option<[u32; 4]>,
    random: Vec<Option<(Vec3, RandomSample)>>,
}

fn channel_mask(plain: &Plain) -> u32 {
    let mut mask = 0;
    for (i, v) in plain.position.iter().chain(&plain.rotation).chain(std::iter::once(&plain.scale)).enumerate() {
        if *v != 0.0 {
            mask |= 1 << i;
        }
    }
    mask
}

fn random_key(noise: &RandomNoise, mask: u32) -> [u32; 4] {
    [noise.scale.to_bits(), noise.evolution.to_bits(), noise.octaves, mask]
}

#[derive(Clone, Copy)]
struct RandomSample {
    position: Vec3,
    rotation: Vec3,
    scale: f32,
}

const EVOLUTION_RADIUS: f32 = 0.5;
const LANE_OFFSET: Vec3 = [61.0, 43.0, 97.0];

const CHANNEL_OFFSETS: [Vec3; 7] = [
    [0.0, 0.0, 0.0],
    [17.0, 31.0, 0.5],
    [34.0, 62.0, 0.5],
    [51.0, 93.0, 0.5],
    [68.0, 124.0, 0.5],
    [85.0, 155.0, 0.5],
    [102.0, 186.0, 0.5],
];

impl RandomSample {
    fn at(noise: &dyn Noise, random: &Random, position: Vec3, mask: u32, lane: usize) -> Self {
        let cfg = &random.noise;
        let base = add(mul(position, 1.0 / cfg.scale.max(1e-6)), mul(LANE_OFFSET, lane as f32));
        let (s, c) = (std::f32::consts::TAU * 2.0 * cfg.evolution).sin_cos();
        let evolution = [0.0, EVOLUTION_RADIUS * (c - 1.0), EVOLUTION_RADIUS * s];
        let channel = |k: usize| {
            if mask & (1 << k) == 0 {
                return 0.0;
            }
            let o = add(CHANNEL_OFFSETS[k], evolution);
            fbm(noise, add(base, o), cfg.octaves, 2.0, 0.5)
        };
        Self {
            position: [channel(0), channel(1), channel(2)],
            rotation: [channel(3), channel(4), channel(5)],
            scale: channel(6),
        }
    }
}

fn target_point(ctx: &Context, target: Option<&str>, point: Vec3, to_cloner: &Mat4) -> Vec3 {
    target
        .and_then(|uid| ctx.node_index(uid))
        .map(|node| to_cloner.transform_point(ctx.worlds[node].translation()))
        .unwrap_or(point)
}

fn attract_one(it: &mut Instance, attract: &Attract, target: Vec3, w: f32) {
    let s = attract.strength * w;
    let k = if attract.spread > 0.0 && s > 0.0 && s < 1.0 {
        let r = hash01(0x5eed, it.index as u64, 0xa77);
        if attract.spread >= 1.0 {
            if r < s { 1.0 } else { 0.0 }
        } else {
            (s + attract.spread * 1.2 * (2.0 * r - 1.0)).clamp(0.0, 1.0)
        }
    } else {
        s.min(1.0)
    };
    it.position = add(it.position, mul(sub(target, it.position), k));
}

fn push_one(it: &mut Instance, push: &PushApart, target: Vec3, w: f32) {
    if let Some(dir) = normalize(sub(it.position, target)) {
        it.position = add(it.position, mul(dir, push.strength * push.distance * w));
    }
}
