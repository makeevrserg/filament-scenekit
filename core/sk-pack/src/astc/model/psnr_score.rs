#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PsnrScore {
    pub(crate) rgb: f64,
    pub(crate) alpha: Option<f64>,
}
