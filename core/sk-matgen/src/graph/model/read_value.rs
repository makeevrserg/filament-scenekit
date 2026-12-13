#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReadValue {
    pub(crate) values: Vec<f64>,
    pub(crate) assumed: bool,
}
