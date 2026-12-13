use crate::manifest::model::{Blend, Field};
use crate::math::model::Mat4;

pub(crate) struct FieldStack<'a> {
    pub(crate) layers: Vec<FieldLayer<'a>>,
    pub(crate) clamp: bool,
}

pub(crate) struct FieldLayer<'a> {
    pub(crate) field: &'a Field,
    pub(crate) to_field: Mat4,
    pub(crate) opacity: f32,
    pub(crate) blend: Blend,
    pub(crate) value: bool,
}
