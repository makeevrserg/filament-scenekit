#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BendBounds {
    pub(crate) origin_y: f32,
    pub(crate) flip: f32,
    pub(crate) low: f32,
    pub(crate) high: f32,
}
