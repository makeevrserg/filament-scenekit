use crate::math::model::Mat4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ModuleSlot {
    pub(crate) module: usize,
    pub(crate) orientation: Mat4,
}
