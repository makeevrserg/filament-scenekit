use crate::math::model::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RandomFrame {
    pub(crate) inverse_scale: f32,
    pub(crate) lane_shift: Vec3,
    pub(crate) offsets: [Vec3; 7],
}
