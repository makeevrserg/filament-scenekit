#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CurlMotion {
    pub(crate) fade: f32,
    pub(crate) arc: f32,
    pub(crate) points: usize,
}
