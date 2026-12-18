#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumberRange {
    pub has_range: bool,
    pub slider_min: f64,
    pub slider_max: f64,
    pub(crate) step: f64,
    pub(crate) spin_min: f64,
    pub(crate) spin_max: f64,
}
