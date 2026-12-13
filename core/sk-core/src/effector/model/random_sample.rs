use crate::math::model::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RandomSample {
    pub(crate) position: Vec3,
    pub(crate) rotation: Vec3,
    pub(crate) scale: f32,
}
