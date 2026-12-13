use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DescriptionLookup<'a> {
    pub(crate) datablocks: HashMap<&'a str, usize>,
    pub(crate) lights: HashMap<&'a str, usize>,
    pub(crate) cameras: HashMap<&'a str, usize>,
    pub(crate) cloner_sources: HashSet<&'a str>,
}
