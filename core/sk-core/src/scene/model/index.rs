use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Index {
    pub(crate) nodes: HashMap<String, usize>,
    pub(crate) effectors: HashMap<String, usize>,
    pub(crate) fields: HashMap<String, usize>,
    pub(crate) parents: Vec<Option<usize>>,
    pub(crate) topo_order: Vec<usize>,
}
