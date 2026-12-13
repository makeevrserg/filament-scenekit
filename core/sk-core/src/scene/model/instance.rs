use crate::math::model::{Quat, Vec3};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Instance {
    pub(crate) index: usize,
    pub(crate) euler: Vec3,
    pub(crate) rest: Vec3,
    pub(crate) position: Vec3,
    pub(crate) rotation: Quat,
    pub(crate) scale: Vec3,
}
