use crate::math::model::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RadialPoint {
    pub(crate) position: Vec3,
    pub(crate) normal: Vec3,
}
