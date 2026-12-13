use crate::math::model::{Quat, Vec3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DeformerFrame {
    pub(crate) translation: Vec3,
    pub(crate) rotation: Quat,
    pub(crate) scale: Vec3,
}
