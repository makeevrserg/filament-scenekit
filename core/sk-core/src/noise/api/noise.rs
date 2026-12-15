use crate::math::model::Vec3;

pub trait Noise: Send + Sync {
    fn noise3(&self, point: Vec3) -> f32;

    fn noise3x4(&self, points: [Vec3; 4]) -> [f32; 4] {
        std::array::from_fn(|lane| self.noise3(points[lane]))
    }
}
