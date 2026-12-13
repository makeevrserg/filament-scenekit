use crate::curve::util::evaluate_curve;
use crate::manifest::model::{Axis, Drive, Field, RandomMode, RandomShape, Remap, Shape};
use crate::math::model::Vec3;
use crate::math::util::compute_length;
use crate::noise::api::Noise;
use crate::noise::util::{compute_seed_offset, hash01};

fn compute_layered_noise(
    noise: &impl Noise,
    point: Vec3,
    octaves: u32,
    lacunarity: f32,
    gain: f32,
) -> f32 {
    let mut sum = 0.0;
    let mut norm = 0.0;
    let mut amplitude = 1.0;
    let mut frequency = 1.0;
    for octave in 0..octaves.max(1) {
        let shift = octave as f32 * 0.37;
        let sample_point = [
            point[0] * frequency + shift * 1.7,
            point[1] * frequency + shift * 2.3,
            point[2] * frequency + shift * 3.1,
        ];
        sum += amplitude * noise.noise3(sample_point);
        norm += amplitude;
        amplitude *= gain;
        frequency *= lacunarity;
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}

fn compute_random_value(
    random: &RandomShape,
    noise: &impl Noise,
    time: f64,
    point: Vec3,
    index: usize,
) -> f32 {
    let driven = match random.drive {
        Drive::Auto => {
            let scaled_time = time as f32 * random.animation_speed * random.time_scale;
            let period = random.loop_period * random.time_scale;
            if period > 0.0 {
                scaled_time.rem_euclid(period)
            } else {
                scaled_time
            }
        }
        Drive::Manual => 0.0,
    };
    let phase_time = driven + random.phase;
    match random.random_mode {
        RandomMode::Noise => {
            let scale = random.scale.max(1e-9);
            let frequency: Vec3 = std::array::from_fn(|axis| {
                random.relative_scale[axis] / scale * random.noise.frequency
            });
            let offset = compute_seed_offset(random.seed, 0xf1e1d);
            let sample_point = std::array::from_fn(|axis| {
                let time_shift = if axis == 2 { phase_time } else { 0.0 };
                point[axis] * frequency[axis] + offset[axis].floor() + time_shift
            });
            let layered = compute_layered_noise(
                noise,
                sample_point,
                random.noise.octaves,
                random.noise.lacunarity,
                random.noise.omega,
            );
            0.5 + 0.5 * layered
        }
        RandomMode::Random | RandomMode::Unsupported => hash01(random.seed, index as u64, 0),
    }
}

fn remap_field_value(remap: &Remap, value: f32) -> f32 {
    if !remap.enabled {
        return value;
    }
    let contoured = if remap.contour.mode == "curve" {
        evaluate_curve(&remap.contour.curve, value)
    } else {
        value
    };
    let oriented = if remap.invert {
        1.0 - contoured
    } else {
        contoured
    };
    let scaled = remap.min + oriented * remap.strength * (remap.max - remap.min);
    let low = remap.min.min(remap.max);
    let high = remap.min.max(remap.max);
    let clamped_low = if remap.clamp_min {
        scaled.max(low)
    } else {
        scaled
    };
    let clamped = if remap.clamp_max {
        clamped_low.min(high)
    } else {
        clamped_low
    };
    clamped * remap.multiplier
}

pub(crate) fn find_field_value(
    field: &Field,
    noise: &impl Noise,
    time: f64,
    point: Vec3,
    index: usize,
) -> Option<f32> {
    let raw = match &field.shape {
        Shape::Sphere(sphere) => {
            let distance = compute_length(point) / sphere.radius.max(1e-6);
            if field.clip_to_shape && distance > 1.0 {
                return None;
            }
            let inner = if field.remap.enabled {
                field.remap.inner_offset.clamp(0.0, 1.0)
            } else {
                0.0
            };
            if distance <= inner {
                1.0
            } else {
                let span = 1.0 - inner;
                let ratio = (1.0 - distance) / span.max(1e-6);
                ratio.clamp(0.0, 1.0)
            }
        }
        Shape::Linear(linear) => {
            let coord = match linear.axis {
                Axis::X => point[0],
                Axis::Y => point[1],
                Axis::Z => point[2],
            };
            let normalized = coord / linear.length.max(1e-6) + 0.5;
            normalized.clamp(0.0, 1.0)
        }
        Shape::Random(random) => compute_random_value(random, noise, time, point, index),
        Shape::Unsupported => return None,
    };
    Some(remap_field_value(&field.remap, raw))
}
