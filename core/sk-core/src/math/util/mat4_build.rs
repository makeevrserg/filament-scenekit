use crate::math::model::{Mat4, Quat, Vec3};
use crate::math::util::mul;

pub(crate) fn build_mat4_from_trs(translation: Vec3, rotation: Quat, scale: Vec3) -> Mat4 {
    let [col0, col1, col2] = rotation.to_matrix3();
    let scaled0 = mul(col0, scale[0]);
    let scaled1 = mul(col1, scale[1]);
    let scaled2 = mul(col2, scale[2]);
    Mat4([
        scaled0[0],
        scaled0[1],
        scaled0[2],
        0.0, //
        scaled1[0],
        scaled1[1],
        scaled1[2],
        0.0, //
        scaled2[0],
        scaled2[1],
        scaled2[2],
        0.0, //
        translation[0],
        translation[1],
        translation[2],
        1.0,
    ])
}
