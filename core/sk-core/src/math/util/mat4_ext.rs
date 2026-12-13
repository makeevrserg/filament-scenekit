use crate::math::model::{Mat4, Vec3};
use crate::math::util::{cross, dot, mul};

impl Mat4 {
    pub(crate) fn extract_translation(&self) -> Vec3 {
        [self.0[12], self.0[13], self.0[14]]
    }

    pub(crate) fn transform_point(&self, point: Vec3) -> Vec3 {
        let m = &self.0;
        [
            m[0] * point[0] + m[4] * point[1] + m[8] * point[2] + m[12],
            m[1] * point[0] + m[5] * point[1] + m[9] * point[2] + m[13],
            m[2] * point[0] + m[6] * point[1] + m[10] * point[2] + m[14],
        ]
    }

    pub(crate) fn invert_affine(&self) -> Mat4 {
        let m = &self.0;
        let col_x = [m[0], m[1], m[2]];
        let col_y = [m[4], m[5], m[6]];
        let col_z = [m[8], m[9], m[10]];
        let row0 = cross(col_y, col_z);
        let row1 = cross(col_z, col_x);
        let row2 = cross(col_x, col_y);
        let det = dot(col_x, row0);
        if det.abs() < 1e-20 {
            return Mat4::IDENTITY;
        }
        let inv = 1.0 / det;
        let inv0 = mul(row0, inv);
        let inv1 = mul(row1, inv);
        let inv2 = mul(row2, inv);
        let translation = self.extract_translation();
        Mat4([
            inv0[0],
            inv1[0],
            inv2[0],
            0.0, //
            inv0[1],
            inv1[1],
            inv2[1],
            0.0, //
            inv0[2],
            inv1[2],
            inv2[2],
            0.0, //
            -dot(inv0, translation),
            -dot(inv1, translation),
            -dot(inv2, translation),
            1.0,
        ])
    }
}
