use crate::math::model::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub symbol: char,
    pub position: Vec3,
    pub heading: Vec3,
    pub left: Vec3,
    pub up: Vec3,
    pub scale: Vec3,
    pub birth: u32,
}
