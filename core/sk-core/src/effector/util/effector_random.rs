use crate::effector::model::{CachedRandomSample, RandomFrame, RandomPass, RandomSample};
use crate::effector::util::apply_plain_transform;
use crate::manifest::model::{Plain, Random, RandomNoise};
use crate::math::model::Vec3;
use crate::math::util::{add, mul};
use crate::noise::api::Noise;
use crate::noise::util::{compute_fbm, compute_fbm4};
use crate::scene::model::{Context, Instance};
use rayon::iter::{IndexedParallelIterator as _, ParallelIterator as _};
use rayon::slice::{ParallelSlice as _, ParallelSliceMut as _};

const PARALLEL_NOISE_EVALUATIONS: usize = 4_096;
const CHUNKS_PER_WORKER: usize = 4;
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

fn build_channel_mask(plain: &Plain) -> u32 {
    plain
        .position
        .iter()
        .chain(&plain.rotation)
        .chain(std::iter::once(&plain.scale))
        .enumerate()
        .fold(0, |mask, (index, value)| {
            if *value != 0.0 {
                mask | (1 << index)
            } else {
                mask
            }
        })
}

fn build_random_key(noise: &RandomNoise, mask: u32) -> [u32; 4] {
    [
        noise.scale.to_bits(),
        noise.evolution.to_bits(),
        noise.octaves,
        mask,
    ]
}

pub(crate) fn compute_random_frame(random: &Random, lane: usize) -> RandomFrame {
    let config = &random.noise;
    let angle = std::f32::consts::TAU * 2.0 * config.evolution;
    let (sin_angle, cos_angle) = angle.sin_cos();
    let evolution = [
        0.0,
        EVOLUTION_RADIUS * (cos_angle - 1.0),
        EVOLUTION_RADIUS * sin_angle,
    ];
    RandomFrame {
        inverse_scale: 1.0 / config.scale.max(1e-6),
        lane_shift: mul(LANE_OFFSET, lane as f32),
        offsets: CHANNEL_OFFSETS.map(|offset| add(offset, evolution)),
    }
}

impl<'a> RandomPass<'a> {
    fn count_misses(
        &self,
        instances: &[Instance],
        weights: &[f32],
        samples: &[Option<CachedRandomSample>],
    ) -> usize {
        let strength = self.random.plain.strength;
        instances
            .iter()
            .zip(weights)
            .zip(samples)
            .filter(|((instance, weight), slot)| {
                let is_cached = slot.is_some_and(|cached| cached.position == instance.position);
                strength * **weight != 0.0 && !is_cached
            })
            .count()
    }

    fn sample(&self, noise: &impl Noise, position: Vec3) -> RandomSample {
        let octaves = self.random.noise.octaves;
        let base = add(
            mul(position, self.frame.inverse_scale),
            self.frame.lane_shift,
        );
        let mut active = [0usize; 7];
        let mut active_count = 0usize;
        for channel_index in 0..7 {
            if self.mask & (1 << channel_index) != 0 {
                active[active_count] = channel_index;
                active_count += 1;
            }
        }
        let mut values = [0.0f32; 7];
        let mut cursor = 0usize;
        while cursor + 4 <= active_count {
            let points = [
                add(base, self.frame.offsets[active[cursor]]),
                add(base, self.frame.offsets[active[cursor + 1]]),
                add(base, self.frame.offsets[active[cursor + 2]]),
                add(base, self.frame.offsets[active[cursor + 3]]),
            ];
            let lanes = compute_fbm4(noise, points, octaves, 2.0, 0.5);
            for lane in 0..4 {
                values[active[cursor + lane]] = lanes[lane];
            }
            cursor += 4;
        }
        while cursor < active_count {
            let channel_index = active[cursor];
            values[channel_index] = compute_fbm(
                noise,
                add(base, self.frame.offsets[channel_index]),
                octaves,
                2.0,
                0.5,
            );
            cursor += 1;
        }
        RandomSample {
            position: [values[0], values[1], values[2]],
            rotation: [values[3], values[4], values[5]],
            scale: values[6],
        }
    }

    fn apply(
        &self,
        noise: &impl Noise,
        instances: &mut [Instance],
        weights: &[f32],
        samples: &mut [Option<CachedRandomSample>],
    ) {
        for ((instance, &weight), slot) in instances.iter_mut().zip(weights).zip(samples.iter_mut())
        {
            if self.random.plain.strength * weight == 0.0 {
                continue;
            }
            let sample = match *slot {
                Some(cached) if cached.position == instance.position => cached.sample,
                _ => {
                    let computed = self.sample(noise, instance.position);
                    *slot = Some(CachedRandomSample {
                        position: instance.position,
                        sample: computed,
                    });
                    computed
                }
            };
            apply_plain_transform(
                instance,
                &self.random.plain,
                weight,
                sample.position,
                sample.rotation,
                sample.scale,
            );
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "internal effector pass avoids bundling transient mutable slices"
)]
pub(crate) fn apply_random_effector(
    ctx: &Context,
    random: &Random,
    instances: &mut [Instance],
    weights: &[f32],
    is_unit_weights: bool,
    cached_key: &mut Option<[u32; 4]>,
    samples: &mut Vec<Option<CachedRandomSample>>,
    lane: usize,
) {
    if random.plain.strength == 0.0 || instances.is_empty() {
        return;
    }
    let mask = build_channel_mask(&random.plain);
    let key = build_random_key(&random.noise, mask);
    let is_cache_reset = *cached_key != Some(key) || samples.len() != instances.len();
    if is_cache_reset {
        samples.clear();
        samples.resize(instances.len(), None);
        *cached_key = Some(key);
    }
    let pass = RandomPass {
        random,
        mask,
        frame: compute_random_frame(random, lane),
    };
    let misses = if is_cache_reset && is_unit_weights {
        instances.len()
    } else {
        pass.count_misses(instances, weights, samples)
    };
    let evaluations = misses * mask.count_ones() as usize * random.noise.octaves.max(1) as usize;
    let workers = ctx.workers.count();
    if workers < 2 || evaluations < PARALLEL_NOISE_EVALUATIONS {
        pass.apply(ctx.noise, instances, weights, samples);
        return;
    }
    let size = instances.len().div_ceil(workers * CHUNKS_PER_WORKER).max(1);
    ctx.workers.run(|| {
        instances
            .par_chunks_mut(size)
            .zip(weights.par_chunks(size))
            .zip(samples.par_chunks_mut(size))
            .for_each(|((chunk, chunk_weights), chunk_samples)| {
                pass.apply(ctx.noise, chunk, chunk_weights, chunk_samples)
            });
    });
}
