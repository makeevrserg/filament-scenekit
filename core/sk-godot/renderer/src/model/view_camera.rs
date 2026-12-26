#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewCamera {
    pub model: [f32; 16],
    pub projection: [f64; 16],
    pub near: f64,
    pub far: f64,
}
