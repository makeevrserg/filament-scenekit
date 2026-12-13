use crate::math::model::{Quat, Vec3};
use crate::math::util::{cross, dot, normalize};
use std::f32::consts::PI;
use std::ops::Mul as _;

pub(crate) fn build_quat_from_axis_angle(axis: Vec3, radians: f32) -> Quat {
    let (sin, cos) = radians.mul(0.5).sin_cos();
    Quat {
        x: axis[0] * sin,
        y: axis[1] * sin,
        z: axis[2] * sin,
        w: cos,
    }
}

pub(crate) fn build_quat_from_euler_xyz_degrees(degrees: Vec3) -> Quat {
    if degrees.map(f32::to_bits) == [0; 3] {
        return Quat::IDENTITY;
    }
    let rot_x = build_quat_from_axis_angle([1.0, 0.0, 0.0], degrees[0].to_radians());
    let rot_y = build_quat_from_axis_angle([0.0, 1.0, 0.0], degrees[1].to_radians());
    let rot_z = build_quat_from_axis_angle([0.0, 0.0, 1.0], degrees[2].to_radians());
    rot_x * rot_y * rot_z
}

pub(crate) fn build_quat_from_to(from: Vec3, to: Vec3) -> Quat {
    let alignment = dot(from, to);
    if alignment < -0.999_999 {
        let axis = normalize(cross([1.0, 0.0, 0.0], from))
            .or_else(|| normalize(cross([0.0, 1.0, 0.0], from)))
            .unwrap_or([0.0, 0.0, 1.0]);
        return build_quat_from_axis_angle(axis, PI);
    }
    let crossed = cross(from, to);
    Quat {
        x: crossed[0],
        y: crossed[1],
        z: crossed[2],
        w: 1.0 + alignment,
    }
    .normalize()
}
