use crate::math::model::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PathSample {
    pub(crate) point: Vec3,
    pub(crate) tangent: Option<Vec3>,
}
