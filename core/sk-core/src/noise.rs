use crate::math::Vec3;

pub trait Noise: Send + Sync {
    fn noise3(&self, p: Vec3) -> f32;
}

#[derive(Clone)]
pub struct Perlin {
    perm: [u8; 512],
}

const REFERENCE: [u8; 256] = [
    151, 160, 137, 91, 90, 15, 131, 13, 201, 95, 96, 53, 194, 233, 7, 225, 140, 36, 103, 30, 69, 142, 8, 99, 37, 240, 21,
    10, 23, 190, 6, 148, 247, 120, 234, 75, 0, 26, 197, 62, 94, 252, 219, 203, 117, 35, 11, 32, 57, 177, 33, 88, 237, 149,
    56, 87, 174, 20, 125, 136, 171, 168, 68, 175, 74, 165, 71, 134, 139, 48, 27, 166, 77, 146, 158, 231, 83, 111, 229, 122,
    60, 211, 133, 230, 220, 105, 92, 41, 55, 46, 245, 40, 244, 102, 143, 54, 65, 25, 63, 161, 1, 216, 80, 73, 209, 76, 132,
    187, 208, 89, 18, 169, 200, 196, 135, 130, 116, 188, 159, 86, 164, 100, 109, 198, 173, 186, 3, 64, 52, 217, 226, 250,
    124, 123, 5, 202, 38, 147, 118, 126, 255, 82, 85, 212, 207, 206, 59, 227, 47, 16, 58, 17, 182, 189, 28, 42, 223, 183,
    170, 213, 119, 248, 152, 2, 44, 154, 163, 70, 221, 153, 101, 155, 167, 43, 172, 9, 129, 22, 39, 253, 19, 98, 108, 110,
    79, 113, 224, 232, 178, 185, 112, 104, 218, 246, 97, 228, 251, 34, 242, 193, 238, 210, 144, 12, 191, 179, 162, 241, 81,
    51, 145, 235, 249, 14, 239, 107, 49, 192, 214, 31, 181, 199, 106, 157, 184, 84, 204, 176, 115, 121, 50, 45, 127, 4,
    150, 254, 138, 236, 205, 93, 222, 114, 67, 29, 24, 72, 243, 141, 128, 195, 78, 66, 215, 61, 156, 180,
];

impl Perlin {
    pub fn new(seed: u32) -> Self {
        let mut table = REFERENCE;
        if seed != 0 {
            let mut state = seed.wrapping_mul(0x9E37_79B9) | 1;
            for i in (1..256).rev() {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                table.swap(i, (state % (i as u32 + 1)) as usize);
            }
        }
        Self { perm: std::array::from_fn(|i| table[i & 255]) }
    }
}

impl Perlin {
    pub fn permutation(&self) -> &[u8; 512] {
        &self.perm
    }
}

impl Default for Perlin {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Noise for Perlin {
    fn noise3(&self, p: Vec3) -> f32 {
        let (x, y, z) = (p[0], p[1], p[2]);
        let (fx, fy, fz) = (x.floor(), y.floor(), z.floor());
        let (xf, yf, zf) = (x - fx, y - fy, z - fz);
        let (xi, yi, zi) = (
            (fx as i64 & 255) as usize,
            (fy as i64 & 255) as usize,
            (fz as i64 & 255) as usize,
        );
        let (u, v, w) = (fade(xf), fade(yf), fade(zf));
        let p = &self.perm;
        let a = p[xi] as usize + yi;
        let aa = p[a] as usize + zi;
        let ab = p[a + 1] as usize + zi;
        let b = p[xi + 1] as usize + yi;
        let ba = p[b] as usize + zi;
        let bb = p[b + 1] as usize + zi;
        mix(
            w,
            mix(
                v,
                mix(u, grad(p[aa], xf, yf, zf), grad(p[ba], xf - 1.0, yf, zf)),
                mix(u, grad(p[ab], xf, yf - 1.0, zf), grad(p[bb], xf - 1.0, yf - 1.0, zf)),
            ),
            mix(
                v,
                mix(u, grad(p[aa + 1], xf, yf, zf - 1.0), grad(p[ba + 1], xf - 1.0, yf, zf - 1.0)),
                mix(u, grad(p[ab + 1], xf, yf - 1.0, zf - 1.0), grad(p[bb + 1], xf - 1.0, yf - 1.0, zf - 1.0)),
            ),
        )
    }
}

pub fn fbm(noise: &(impl Noise + ?Sized), p: Vec3, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
    let (mut sum, mut norm, mut amplitude, mut frequency) = (0.0, 0.0, 1.0, 1.0);
    for _ in 0..octaves.max(1) {
        sum += amplitude * noise.noise3([p[0] * frequency, p[1] * frequency, p[2] * frequency]);
        norm += amplitude;
        amplitude *= gain;
        frequency *= lacunarity;
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}

pub fn seed_offset(seed: u64, channel: u64) -> Vec3 {
    std::array::from_fn(|axis| hash01(seed, channel, axis as u64) * 256.0)
}

pub fn hash01(a: u64, b: u64, c: u64) -> f32 {
    let mut z = a
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(b.wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add(c.wrapping_mul(0x94D0_49BB_1331_11EB))
        .wrapping_add(0x2545_F491_4F6C_DD1D);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn mix(t: f32, a: f32, b: f32) -> f32 {
    a + t * (b - a)
}

fn grad(hash: u8, x: f32, y: f32, z: f32) -> f32 {
    let h = hash & 15;
    let u = if h < 8 { x } else { y };
    let v = if h < 4 {
        y
    } else if h == 12 || h == 14 {
        x
    } else {
        z
    };
    (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
}
