use crate::deformer::model::BendBounds;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BendEval {
    pub(crate) bounds: BendBounds,
    pub(crate) cos_angle: f32,
    pub(crate) sin_angle: f32,
    pub(crate) cos_phi: f32,
    pub(crate) sin_phi: f32,
    pub(crate) height: f32,
    pub(crate) xm: f32,
    pub(crate) radius: f32,
    pub(crate) theta: f32,
}
