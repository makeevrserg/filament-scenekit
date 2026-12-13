use crate::math::model::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CrossFrame {
    pub(crate) left: Vec3,
    pub(crate) up: Vec3,
}
