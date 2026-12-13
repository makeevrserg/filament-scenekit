use crate::math::model::Vec3;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Path {
    pub(crate) pen: Option<char>,
    pub(crate) root: f32,
    pub(crate) points: Vec<PathPoint>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PathPoint {
    pub(crate) position: Vec3,
    pub(crate) up: Vec3,
    pub(crate) width: f32,
    pub(crate) distance: f32,
    pub(crate) node: u32,
    pub(crate) stage: u32,
}
