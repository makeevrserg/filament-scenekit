use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FrameLookup {
    pub(crate) nodes: HashMap<String, u32>,
    pub(crate) datablocks: HashMap<String, u32>,
    pub(crate) lsystems: HashMap<String, u32>,
}
