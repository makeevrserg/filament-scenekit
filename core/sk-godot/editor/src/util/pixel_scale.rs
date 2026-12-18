use std::ops::Mul;

pub(crate) fn scale_pixels(value: f64, scale: f32) -> i32 {
    value.mul(f64::from(scale)).round() as i32
}
