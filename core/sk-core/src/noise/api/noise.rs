use crate::math::model::Vec3;

pub trait Noise: Send + Sync {
    fn noise3(&self, point: Vec3) -> f32;
}
