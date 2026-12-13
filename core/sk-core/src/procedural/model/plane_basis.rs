use crate::math::model::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PlaneBasis {
    pub(crate) u_axis: Vec3,
    pub(crate) v_axis: Vec3,
    pub(crate) normal: Vec3,
}
