#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Dirty {
    pub(crate) nodes: bool,
    pub(crate) effectors: Vec<bool>,
    pub(crate) fields: Vec<bool>,
    pub(crate) generators: Vec<bool>,
    pub(crate) locals: Vec<bool>,
}
