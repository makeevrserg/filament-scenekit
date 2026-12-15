use crate::curl::model::{DampingPoint, DriveTiming, PathSample};
use crate::manifest::model::{Curl, Drive};
use crate::math::model::{Quat, Vec3};
use crate::math::util::{add, lerp, mul, normalize, smoothstep, sub};
use crate::noise::api::Noise;
use crate::noise::util::{compute_fbm4, compute_seed_offset, hash01};
use std::array::from_fn;
use std::ops::Div as _;
use std::time::Duration;

pub(crate) const STEP: f32 = 0.05;
pub(crate) const LIFE_CYCLE_MAX_CLONES: usize = 20000;
const INTRO_DURATION: Duration = Duration::from_millis(300);
const DAMPING: [DampingPoint; 8] = [
    DampingPoint {
        roughness: 0.0,
        factor: 1.0,
    },
    DampingPoint {
        roughness: 0.1,
        factor: 0.922,
    },
    DampingPoint {
        roughness: 0.2,
        factor: 0.784,
    },
    DampingPoint {
        roughness: 0.3,
        factor: 0.678,
    },
    DampingPoint {
        roughness: 0.4,
        factor: 0.609,
    },
    DampingPoint {
        roughness: 0.6,
        factor: 0.535,
    },
    DampingPoint {
        roughness: 0.8,
        factor: 0.5,
    },
    DampingPoint {
        roughness: 1.0,
        factor: 0.481,
    },
];

pub(crate) fn compute_intro(elapsed: Duration) -> f32 {
    smoothstep(elapsed.as_secs_f32() / INTRO_DURATION.as_secs_f32())
}

pub(crate) fn resolve_drive_timing(params: &Curl, elapsed: Duration) -> DriveTiming {
    let loop_period = if params.loop_period.abs() > 1e-6 {
        params.loop_period as f64
    } else {
        1.0
    };
    match params.drive {
        Drive::Auto => DriveTiming {
            drive_time: elapsed,
            phase: 0.0,
            loop_period,
        },
        Drive::Manual => DriveTiming {
            drive_time: Duration::ZERO,
            phase: params.phase,
            loop_period,
        },
    }
}

pub(crate) fn compute_ramp(value: f32, width: f32) -> f32 {
    if width <= 0.0 {
        1.0
    } else {
        smoothstep(value / width)
    }
}

pub(crate) fn slerp_identity(quat: Quat, factor: f32) -> Quat {
    Quat {
        x: quat.x * factor,
        y: quat.y * factor,
        z: quat.z * factor,
        w: lerp(1.0, quat.w, factor),
    }
    .normalize()
}

pub(crate) fn resolve_align_axis(axis: &str) -> Vec3 {
    match axis {
        "+x" => [1.0, 0.0, 0.0],
        "-x" => [-1.0, 0.0, 0.0],
        "-y" => [0.0, -1.0, 0.0],
        "+z" => [0.0, 0.0, 1.0],
        "-z" => [0.0, 0.0, -1.0],
        _ => [0.0, 1.0, 0.0],
    }
}

pub(crate) fn compute_laps(params: &Curl, index: u64) -> u32 {
    let laps_span = params.laps_max.saturating_sub(params.laps_min) + 1;
    let raw_offset = (hash01(params.seed, index, 3) * laps_span as f32) as u32;
    params.laps_min + raw_offset.min(laps_span - 1)
}

pub(crate) fn compute_flow(
    noise: &impl Noise,
    params: &Curl,
    scale: f32,
    point: Vec3,
    field: u64,
    octaves: u32,
) -> Vec3 {
    let inv = 1.0 / scale.max(1e-6);
    let scaled = mul(point, inv);
    let epsilon = 1e-3;
    let seed = params.seed;
    let base = 3 * field;
    let offsets: [Vec3; 3] = from_fn(|channel| compute_seed_offset(seed, channel as u64 + base));
    let channel_partials = |channel: usize, first: usize, second: usize| {
        let shift = |axis: usize, sign: f32| {
            let mut delta = [0.0; 3];
            delta[axis] = epsilon;
            let delta = if sign < 0.0 { mul(delta, -1.0) } else { delta };
            add(add(scaled, delta), offsets[channel])
        };
        let values = compute_fbm4(
            noise,
            [
                shift(first, 1.0),
                shift(first, -1.0),
                shift(second, 1.0),
                shift(second, -1.0),
            ],
            octaves,
            2.0,
            params.roughness,
        );
        (
            (values[0] - values[1]) / (2.0 * epsilon),
            (values[2] - values[3]) / (2.0 * epsilon),
        )
    };
    let (d0z, d0y) = channel_partials(0, 2, 1);
    let (d1z, d1x) = channel_partials(1, 2, 0);
    let (d2y, d2x) = channel_partials(2, 1, 0);
    [d2y - d1z, d0z - d2x, d1x - d0y]
}

pub(crate) fn compute_velocity(noise: &impl Noise, params: &Curl, scale: f32, point: Vec3) -> Vec3 {
    compute_flow(noise, params, scale, point, 0, params.octaves)
}

pub(crate) fn compute_damping(roughness: f32, octaves: u32) -> f32 {
    if octaves <= 1 {
        return 1.0;
    }
    let clamped = roughness.clamp(0.0, 1.0);
    let slot = DAMPING
        .iter()
        .position(|point| point.roughness >= clamped)
        .unwrap_or(DAMPING.len() - 1)
        .max(1);
    let prev = DAMPING[slot - 1];
    let next = DAMPING[slot];
    let ratio = (clamped - prev.roughness) / (next.roughness - prev.roughness);
    let two = lerp(prev.factor, next.factor, ratio.clamp(0.0, 1.0));
    two.powf(1.0 + 0.7 * (octaves - 2) as f32)
}

pub(crate) fn sample_path(path: &[Vec3], distance: f32) -> PathSample {
    if path.len() < 2 || distance <= 0.0 {
        let tangent = (path.len() >= 2)
            .then(|| normalize(sub(path[1], path[0])))
            .flatten();
        return PathSample {
            point: path.first().copied().unwrap_or([0.0; 3]),
            tangent,
        };
    }
    let scaled = distance.div(STEP).min((path.len() - 1) as f32);
    let raw_index = scaled.floor() as usize;
    let segment_index = raw_index.min(path.len() - 2);
    let fraction = scaled - segment_index as f32;
    let start = path[segment_index];
    let end = path[segment_index + 1];
    let tangent = sub(end, start);
    PathSample {
        point: add(start, mul(tangent, fraction)),
        tangent: normalize(tangent),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noise::perlin::Perlin;
    use crate::noise::util::compute_fbm;

    fn scalar_flow(noise: &Perlin, params: &Curl, scale: f32, point: Vec3) -> Vec3 {
        let scaled = mul(point, 1.0 / scale.max(1e-6));
        let epsilon = 1e-3;
        let offsets: [Vec3; 3] =
            from_fn(|channel| compute_seed_offset(params.seed, channel as u64));
        let potential = |channel: usize, delta: Vec3| {
            let at = add(add(scaled, delta), offsets[channel]);
            compute_fbm(noise, at, params.octaves, 2.0, params.roughness)
        };
        let partial = |channel: usize, axis: usize| {
            let mut delta = [0.0; 3];
            delta[axis] = epsilon;
            (potential(channel, delta) - potential(channel, mul(delta, -1.0))) / (2.0 * epsilon)
        };
        [
            partial(2, 1) - partial(1, 2),
            partial(0, 2) - partial(2, 0),
            partial(1, 0) - partial(0, 1),
        ]
    }

    #[test]
    fn flow_matches_scalar_reference() {
        let noise = Perlin::new(3);
        for (octaves, roughness) in [(1, 0.0), (2, 0.0), (3, 0.5)] {
            let params = Curl {
                seed: 7,
                octaves,
                roughness,
                ..Curl::default()
            };
            for index in 0..20_000u64 {
                let point: Vec3 = from_fn(|axis| (hash01(index, 9, axis as u64) - 0.5) * 40.0);
                let scale = 0.5 + hash01(index, 10, 0) * 3.0;
                let lanes = compute_flow(&noise, &params, scale, point, 0, octaves);
                assert_eq!(lanes, scalar_flow(&noise, &params, scale, point));
            }
        }
    }
}
