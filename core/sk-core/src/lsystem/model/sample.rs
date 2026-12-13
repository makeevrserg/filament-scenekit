use crate::math::model::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sample {
    pub(crate) position: Vec3,
    pub(crate) up: Vec3,
    pub(crate) width: f32,
    pub(crate) distance: f32,
    pub(crate) v: f32,
    pub(crate) route: [f32; 2],
}
