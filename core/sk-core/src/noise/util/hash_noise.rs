use crate::math::model::Vec3;
use crate::noise::api::Noise;

pub(crate) fn compute_fade(param: f32) -> f32 {
    param * param * param * (param * (param * 6.0 - 15.0) + 10.0)
}

pub(crate) fn mix_scalar(weight: f32, start: f32, end: f32) -> f32 {
    start + weight * (end - start)
}

pub(crate) fn compute_grad(hash: u8, x: f32, y: f32, z: f32) -> f32 {
    let low_bits = hash & 15;
    let first = if low_bits < 8 { x } else { y };
    let second = if low_bits < 4 {
        y
    } else if low_bits == 12 || low_bits == 14 {
        x
    } else {
        z
    };
    let signed_first = if low_bits & 1 == 0 { first } else { -first };
    let signed_second = if low_bits & 2 == 0 { second } else { -second };
    signed_first + signed_second
}

pub(crate) fn hash01(first: u64, second: u64, third: u64) -> f32 {
    let mut state = first
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(second.wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add(third.wrapping_mul(0x94D0_49BB_1331_11EB))
        .wrapping_add(0x2545_F491_4F6C_DD1D);
    state = (state ^ (state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    state = (state ^ (state >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    state ^= state >> 31;
    (state >> 40) as f32 / (1u64 << 24) as f32
}

pub(crate) fn compute_seed_offset(seed: u64, channel: u64) -> Vec3 {
    std::array::from_fn(|axis| hash01(seed, channel, axis as u64) * 256.0)
}

pub(crate) fn compute_fbm4(
    noise: &(impl Noise + ?Sized),
    points: [Vec3; 4],
    octaves: u32,
    lacunarity: f32,
    gain: f32,
) -> [f32; 4] {
    let mut sum = [0.0f32; 4];
    let mut norm = 0.0;
    let mut amplitude = 1.0;
    let mut frequency = 1.0;
    for _ in 0..octaves.max(1) {
        if amplitude == 0.0 {
            break;
        }
        let scaled = std::array::from_fn(|lane| {
            let point: Vec3 = points[lane];
            [
                point[0] * frequency,
                point[1] * frequency,
                point[2] * frequency,
            ]
        });
        let values = noise.noise3x4(scaled);
        for lane in 0..4 {
            sum[lane] += amplitude * values[lane];
        }
        norm += amplitude;
        amplitude *= gain;
        frequency *= lacunarity;
    }
    std::array::from_fn(|lane| if norm > 0.0 { sum[lane] / norm } else { 0.0 })
}

pub(crate) fn compute_fbm(
    noise: &(impl Noise + ?Sized),
    point: Vec3,
    octaves: u32,
    lacunarity: f32,
    gain: f32,
) -> f32 {
    let mut sum = 0.0;
    let mut norm = 0.0;
    let mut amplitude = 1.0;
    let mut frequency = 1.0;
    for _ in 0..octaves.max(1) {
        if amplitude == 0.0 {
            break;
        }
        sum += amplitude
            * noise.noise3([
                point[0] * frequency,
                point[1] * frequency,
                point[2] * frequency,
            ]);
        norm += amplitude;
        amplitude *= gain;
        frequency *= lacunarity;
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}
