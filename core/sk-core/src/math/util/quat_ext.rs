use crate::math::model::{Quat, Vec3};
use crate::math::util::{add, cross, mul};

impl Quat {
    pub(crate) fn normalize(self) -> Self {
        let len_sq = self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w;
        let length = len_sq.sqrt();
        if length < 1e-12 {
            return Self::IDENTITY;
        }
        Self {
            x: self.x / length,
            y: self.y / length,
            z: self.z / length,
            w: self.w / length,
        }
    }

    pub(crate) fn rotate(self, vector: Vec3) -> Vec3 {
        let imaginary = [self.x, self.y, self.z];
        let twice_cross = mul(cross(imaginary, vector), 2.0);
        add(
            add(vector, mul(twice_cross, self.w)),
            cross(imaginary, twice_cross),
        )
    }

    pub(crate) fn to_matrix3(self) -> [Vec3; 3] {
        let Self { x, y, z, w } = self;
        [
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y + z * w),
                2.0 * (x * z - y * w),
            ],
            [
                2.0 * (x * y - z * w),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z + x * w),
            ],
            [
                2.0 * (x * z + y * w),
                2.0 * (y * z - x * w),
                1.0 - 2.0 * (x * x + y * y),
            ],
        ]
    }
}
