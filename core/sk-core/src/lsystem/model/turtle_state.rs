use crate::math::model::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TurtleState {
    pub(crate) position: Vec3,
    pub(crate) heading: Vec3,
    pub(crate) left: Vec3,
    pub(crate) up: Vec3,
    pub(crate) width: f64,
    pub(crate) step: f64,
    pub(crate) angle: f64,
    pub(crate) distance: f64,
    pub(crate) path: usize,
    pub(crate) pen: Option<char>,
    pub(crate) pen_root: f64,
    pub(crate) origin: usize,
    pub(crate) node: u32,
}
