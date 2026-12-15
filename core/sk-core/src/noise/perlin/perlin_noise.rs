use crate::math::model::Vec3;
use crate::noise::api::Noise;
use crate::noise::util::{compute_fade, compute_grad, mix_scalar};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Perlin {
    perm: [u8; 512],
}

impl Perlin {
    pub fn new(seed: u32) -> Self {
        let mut table = Self::REFERENCE;
        if seed != 0 {
            let mut state = seed.wrapping_mul(0x9E37_79B9) | 1;
            for index in (1..256).rev() {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                table.swap(index, (state % (index as u32 + 1)) as usize);
            }
        }
        Self {
            perm: std::array::from_fn(|index| table[index & 255]),
        }
    }

    pub fn permutation(&self) -> &[u8; 512] {
        &self.perm
    }

    const REFERENCE: [u8; 256] = [
        151, 160, 137, 91, 90, 15, 131, 13, 201, 95, 96, 53, 194, 233, 7, 225, 140, 36, 103, 30,
        69, 142, 8, 99, 37, 240, 21, 10, 23, 190, 6, 148, 247, 120, 234, 75, 0, 26, 197, 62, 94,
        252, 219, 203, 117, 35, 11, 32, 57, 177, 33, 88, 237, 149, 56, 87, 174, 20, 125, 136, 171,
        168, 68, 175, 74, 165, 71, 134, 139, 48, 27, 166, 77, 146, 158, 231, 83, 111, 229, 122, 60,
        211, 133, 230, 220, 105, 92, 41, 55, 46, 245, 40, 244, 102, 143, 54, 65, 25, 63, 161, 1,
        216, 80, 73, 209, 76, 132, 187, 208, 89, 18, 169, 200, 196, 135, 130, 116, 188, 159, 86,
        164, 100, 109, 198, 173, 186, 3, 64, 52, 217, 226, 250, 124, 123, 5, 202, 38, 147, 118,
        126, 255, 82, 85, 212, 207, 206, 59, 227, 47, 16, 58, 17, 182, 189, 28, 42, 223, 183, 170,
        213, 119, 248, 152, 2, 44, 154, 163, 70, 221, 153, 101, 155, 167, 43, 172, 9, 129, 22, 39,
        253, 19, 98, 108, 110, 79, 113, 224, 232, 178, 185, 112, 104, 218, 246, 97, 228, 251, 34,
        242, 193, 238, 210, 144, 12, 191, 179, 162, 241, 81, 51, 145, 235, 249, 14, 239, 107, 49,
        192, 214, 31, 181, 199, 106, 157, 184, 84, 204, 176, 115, 121, 50, 45, 127, 4, 150, 254,
        138, 236, 205, 93, 222, 114, 67, 29, 24, 72, 243, 141, 128, 195, 78, 66, 215, 61, 156, 180,
    ];
}

impl Perlin {
    fn find_cell(&self, point: Vec3) -> (Vec3, [u8; 8]) {
        let [x, y, z] = point;
        let fx = x.floor();
        let fy = y.floor();
        let fz = z.floor();
        let xi = (fx as i64 & 255) as usize;
        let yi = (fy as i64 & 255) as usize;
        let zi = (fz as i64 & 255) as usize;
        let perm = &self.perm;
        let a = perm[xi] as usize + yi;
        let aa = perm[a] as usize + zi;
        let ab = perm[a + 1] as usize + zi;
        let b = perm[xi + 1] as usize + yi;
        let ba = perm[b] as usize + zi;
        let bb = perm[b + 1] as usize + zi;
        let corners = [aa, ba, ab, bb, aa + 1, ba + 1, ab + 1, bb + 1];
        ([x - fx, y - fy, z - fz], corners.map(|index| perm[index]))
    }
}

impl Noise for Perlin {
    fn noise3(&self, point: Vec3) -> f32 {
        let x = point[0];
        let y = point[1];
        let z = point[2];
        let fx = x.floor();
        let fy = y.floor();
        let fz = z.floor();
        let xf = x - fx;
        let yf = y - fy;
        let zf = z - fz;
        let xi = (fx as i64 & 255) as usize;
        let yi = (fy as i64 & 255) as usize;
        let zi = (fz as i64 & 255) as usize;
        let u = compute_fade(xf);
        let v = compute_fade(yf);
        let w = compute_fade(zf);
        let perm = &self.perm;
        let a = perm[xi] as usize + yi;
        let aa = perm[a] as usize + zi;
        let ab = perm[a + 1] as usize + zi;
        let b = perm[xi + 1] as usize + yi;
        let ba = perm[b] as usize + zi;
        let bb = perm[b + 1] as usize + zi;
        mix_scalar(
            w,
            mix_scalar(
                v,
                mix_scalar(
                    u,
                    compute_grad(perm[aa], xf, yf, zf),
                    compute_grad(perm[ba], xf - 1.0, yf, zf),
                ),
                mix_scalar(
                    u,
                    compute_grad(perm[ab], xf, yf - 1.0, zf),
                    compute_grad(perm[bb], xf - 1.0, yf - 1.0, zf),
                ),
            ),
            mix_scalar(
                v,
                mix_scalar(
                    u,
                    compute_grad(perm[aa + 1], xf, yf, zf - 1.0),
                    compute_grad(perm[ba + 1], xf - 1.0, yf, zf - 1.0),
                ),
                mix_scalar(
                    u,
                    compute_grad(perm[ab + 1], xf, yf - 1.0, zf - 1.0),
                    compute_grad(perm[bb + 1], xf - 1.0, yf - 1.0, zf - 1.0),
                ),
            ),
        )
    }

    fn noise3x4(&self, points: [Vec3; 4]) -> [f32; 4] {
        let mut xf = [0.0f32; 4];
        let mut yf = [0.0f32; 4];
        let mut zf = [0.0f32; 4];
        let mut hashes = [[0u8; 4]; 8];
        for lane in 0..4 {
            let (fraction, corners) = self.find_cell(points[lane]);
            [xf[lane], yf[lane], zf[lane]] = fraction;
            for (corner, &hash) in corners.iter().enumerate() {
                hashes[corner][lane] = hash;
            }
        }
        let u: [f32; 4] = std::array::from_fn(|l| compute_fade(xf[l]));
        let v: [f32; 4] = std::array::from_fn(|l| compute_fade(yf[l]));
        let w: [f32; 4] = std::array::from_fn(|l| compute_fade(zf[l]));
        let x1: [f32; 4] = std::array::from_fn(|l| xf[l] - 1.0);
        let y1: [f32; 4] = std::array::from_fn(|l| yf[l] - 1.0);
        let z1: [f32; 4] = std::array::from_fn(|l| zf[l] - 1.0);
        let g000: [f32; 4] =
            std::array::from_fn(|l| compute_grad(hashes[0][l], xf[l], yf[l], zf[l]));
        let g100: [f32; 4] =
            std::array::from_fn(|l| compute_grad(hashes[1][l], x1[l], yf[l], zf[l]));
        let g010: [f32; 4] =
            std::array::from_fn(|l| compute_grad(hashes[2][l], xf[l], y1[l], zf[l]));
        let g110: [f32; 4] =
            std::array::from_fn(|l| compute_grad(hashes[3][l], x1[l], y1[l], zf[l]));
        let g001: [f32; 4] =
            std::array::from_fn(|l| compute_grad(hashes[4][l], xf[l], yf[l], z1[l]));
        let g101: [f32; 4] =
            std::array::from_fn(|l| compute_grad(hashes[5][l], x1[l], yf[l], z1[l]));
        let g011: [f32; 4] =
            std::array::from_fn(|l| compute_grad(hashes[6][l], xf[l], y1[l], z1[l]));
        let g111: [f32; 4] =
            std::array::from_fn(|l| compute_grad(hashes[7][l], x1[l], y1[l], z1[l]));
        std::array::from_fn(|l| {
            mix_scalar(
                w[l],
                mix_scalar(
                    v[l],
                    mix_scalar(u[l], g000[l], g100[l]),
                    mix_scalar(u[l], g010[l], g110[l]),
                ),
                mix_scalar(
                    v[l],
                    mix_scalar(u[l], g001[l], g101[l]),
                    mix_scalar(u[l], g011[l], g111[l]),
                ),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noise::util::{compute_fbm, compute_fbm4, hash01};

    #[test]
    fn lanes_match_scalar() {
        let noise = Perlin::new(7);
        for index in 0..200_000u64 {
            let points: [Vec3; 4] = std::array::from_fn(|lane| {
                std::array::from_fn(|axis| (hash01(index, lane as u64, axis as u64) - 0.5) * 600.0)
            });
            let lanes = noise.noise3x4(points);
            for lane in 0..4 {
                assert_eq!(lanes[lane].to_bits(), noise.noise3(points[lane]).to_bits());
            }
            for gain in [0.0, 0.5] {
                let fbm = compute_fbm4(&noise, points, 2, 2.0, gain);
                for lane in 0..4 {
                    assert_eq!(fbm[lane], compute_fbm(&noise, points[lane], 2, 2.0, gain));
                }
            }
        }
    }
}
