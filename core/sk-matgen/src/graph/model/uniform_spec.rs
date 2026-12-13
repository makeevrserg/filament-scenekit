use crate::graph::model::Ty;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct UniformSpec {
    pub(crate) name: &'static str,
    pub(crate) ty: Ty,
    pub(crate) assumed: &'static [f64],
}
