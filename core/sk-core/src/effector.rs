use crate::curl::{self, CurlCache};
use crate::field::FieldStack;
use crate::manifest::{Attract, Effector, EffectorParams, Plain, PushApart, Random, RandomNoise};
use crate::math::{Mat4, Vec3, add, mul, mul_each, normalize, sub};
use crate::noise::{fbm, hash01};
use crate::parallel;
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
    let EffectorCache { curl, random_key: cached_key, random: samples, weights } = cache;
    weights.clear();
    weights.extend(instances.iter().map(|it| fields.weight(ctx.noise, ctx.time, cloner_world.transform_point(it.position), it.index)));
    let to_cloner = cloner_world.inverse_affine();
    match &effector.params {
        EffectorParams::Plain(plain) => {
            for (it, &w) in instances.iter_mut().zip(weights.iter()) {
                transform(it, plain, w, [1.0; 3], [1.0; 3], 1.0);
            }
        }
        EffectorParams::Random(random) => {
            let mask = channel_mask(&random.plain);
            let key = random_key(&random.noise, mask);
            if *cached_key != Some(key) || samples.len() != instances.len() {
                samples.clear();
                samples.resize(instances.len(), None);
                *cached_key = Some(key);
            }
            let pass = RandomPass::new(ctx, random, mask, lane);
            let evaluations = pass.count_misses(instances, weights, samples) * mask.count_ones() as usize * random.noise.octaves.max(1) as usize;
            let workers = parallel::count_workers();
            if workers < 2 || evaluations < PARALLEL_NOISE_EVALUATIONS {
                pass.apply(instances, weights, samples);
            } else {
                let size = instances.len().div_ceil(workers * CHUNKS_PER_WORKER).max(1);
                let chunks = instances.chunks_mut(size).zip(weights.chunks(size)).zip(samples.chunks_mut(size));
                parallel::drain(workers, chunks, |((chunk, chunk_weights), chunk_samples)| pass.apply(chunk, chunk_weights, chunk_samples));
            }
        }
        EffectorParams::Attract(attract) => {
            let target = target_point(ctx, attract.target.as_deref(), attract.point, &to_cloner);
            for (it, &w) in instances.iter_mut().zip(weights.iter()) {
                attract_one(it, attract, target, w);
            }
        }
        EffectorParams::PushApart(push) => {
            let target = target_point(ctx, push.target.as_deref(), push.point, &to_cloner);
            for (it, &w) in instances.iter_mut().zip(weights.iter()) {
                push_one(it, push, target, w);
            }
        }
        EffectorParams::Curl(params) => curl::apply(ctx, params, instances, weights, curl),
        EffectorParams::Unsupported => {}
    }
}

const PARALLEL_NOISE_EVALUATIONS: usize = 10_000;
const CHUNKS_PER_WORKER: usize = 4;

type RandomSlot = Option<(Vec3, RandomSample)>;

struct RandomPass<'a, 'b> {
    ctx: &'a Context<'b>,
    random: &'a Random,
    mask: u32,
    inverse_scale: f32,
    lane_shift: Vec3,
    offsets: [Vec3; 7],
}

impl<'a, 'b> RandomPass<'a, 'b> {
    fn new(ctx: &'a Context<'b>, random: &'a Random, mask: u32, lane: usize) -> Self {
        let RandomFrame { inverse_scale, lane_shift, offsets } = compute_random_frame(random, lane);
        Self { ctx, random, mask, inverse_scale, lane_shift, offsets }
    }

    fn count_misses(&self, instances: &[Instance], weights: &[f32], samples: &[RandomSlot]) -> usize {
        let strength = self.random.plain.strength;
        instances
            .iter()
            .zip(weights)
            .zip(samples)
            .filter(|((it, w), slot)| strength * **w != 0.0 && !matches!(slot, Some((at, _)) if *at == it.position))
            .count()
    }

    fn sample(&self, position: Vec3) -> RandomSample {
        let octaves = self.random.noise.octaves;
        let base = add(mul(position, self.inverse_scale), self.lane_shift);
        let channel = |k: usize| {
            if self.mask & (1 << k) == 0 {
                return 0.0;
            }
            fbm(self.ctx.noise, add(base, self.offsets[k]), octaves, 2.0, 0.5)
        };
        RandomSample {
            position: [channel(0), channel(1), channel(2)],
            rotation: [channel(3), channel(4), channel(5)],
            scale: channel(6),
        }
    }

    fn apply(&self, instances: &mut [Instance], weights: &[f32], samples: &mut [RandomSlot]) {
        for ((it, &w), slot) in instances.iter_mut().zip(weights).zip(samples.iter_mut()) {
            if self.random.plain.strength * w == 0.0 {
                continue;
            }
            let n = match *slot {
                Some((at, n)) if at == it.position => n,
                _ => {
                    let n = self.sample(it.position);
                    *slot = Some((it.position, n));
                    n
                }
            };
            transform(it, &self.random.plain, w, n.position, n.rotation, n.scale);
        }
    }
}

pub(crate) struct RandomFrame {
    pub inverse_scale: f32,
    pub lane_shift: Vec3,
    pub offsets: [Vec3; 7],
}

pub(crate) fn compute_random_frame(random: &Random, lane: usize) -> RandomFrame {
    let cfg = &random.noise;
    let (s, c) = (std::f32::consts::TAU * 2.0 * cfg.evolution).sin_cos();
    let evolution = [0.0, EVOLUTION_RADIUS * (c - 1.0), EVOLUTION_RADIUS * s];
    RandomFrame {
        inverse_scale: 1.0 / cfg.scale.max(1e-6),
        lane_shift: mul(LANE_OFFSET, lane as f32),
        offsets: CHANNEL_OFFSETS.map(|offset| add(offset, evolution)),
    }
}

fn transform(it: &mut Instance, plain: &Plain, w: f32, np: Vec3, nr: Vec3, ns: f32) {
    let k = plain.strength * w;
    it.position = add(it.position, mul(mul_each(plain.position, np), k));
    it.euler = add(it.euler, mul(mul_each(plain.rotation, nr), k));
    it.scale = mul(it.scale, (1.0 + plain.scale * ns * k).max(0.0));
}

#[derive(Clone, Default)]
pub(crate) struct EffectorCache {
    pub curl: Option<CurlCache>,
    random_key: Option<[u32; 4]>,
    random: Vec<RandomSlot>,
    weights: Vec<f32>,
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

pub(crate) fn target_point(ctx: &Context, target: Option<&str>, point: Vec3, to_cloner: &Mat4) -> Vec3 {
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
