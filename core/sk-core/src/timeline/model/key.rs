use crate::timeline::model::Interp;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Key {
    pub(crate) position: f64,
    pub(crate) value: Vec<f64>,
    pub(crate) interp: Interp,
    pub(crate) tangent_in: Option<TangentHandle>,
    pub(crate) tangent_out: Option<TangentHandle>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TangentHandle {
    pub(crate) dx: f64,
    pub(crate) dy: Vec<f64>,
}
