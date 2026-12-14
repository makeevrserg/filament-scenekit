use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Usage {
    pub(crate) generated: HashSet<String>,
    pub(crate) instanced: HashSet<String>,
    pub(crate) mesh: HashSet<String>,
    pub(crate) flow: HashSet<String>,
}
