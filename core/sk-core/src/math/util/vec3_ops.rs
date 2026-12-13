use crate::math::model::Vec3;

pub(crate) fn add(left: Vec3, right: Vec3) -> Vec3 {
    [left[0] + right[0], left[1] + right[1], left[2] + right[2]]
}

pub(crate) fn sub(left: Vec3, right: Vec3) -> Vec3 {
    [left[0] - right[0], left[1] - right[1], left[2] - right[2]]
}

pub(crate) fn mul(vector: Vec3, factor: f32) -> Vec3 {
    [vector[0] * factor, vector[1] * factor, vector[2] * factor]
}

pub(crate) fn mul_each(left: Vec3, right: Vec3) -> Vec3 {
    [left[0] * right[0], left[1] * right[1], left[2] * right[2]]
}

pub(crate) fn dot(left: Vec3, right: Vec3) -> f32 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

pub(crate) fn cross(left: Vec3, right: Vec3) -> Vec3 {
    [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ]
}

pub(crate) fn compute_length(vector: Vec3) -> f32 {
    dot(vector, vector).sqrt()
}

pub(crate) fn normalize(vector: Vec3) -> Option<Vec3> {
    let length = compute_length(vector);
    (length > 1e-12).then(|| mul(vector, 1.0 / length))
}

pub(crate) fn lerp(start: f32, end: f32, weight: f32) -> f32 {
    start + (end - start) * weight
}

pub(crate) fn smoothstep(value: f32) -> f32 {
    let clamped = value.clamp(0.0, 1.0);
    clamped * clamped * (3.0 - 2.0 * clamped)
}
