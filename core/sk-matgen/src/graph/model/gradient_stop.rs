#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GradientStop {
    pub(crate) position: f64,
    pub(crate) color: Vec<f64>,
}
