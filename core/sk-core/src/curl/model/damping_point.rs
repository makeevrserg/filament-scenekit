#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DampingPoint {
    pub(crate) roughness: f32,
    pub(crate) factor: f32,
}
