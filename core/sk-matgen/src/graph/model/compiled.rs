use crate::graph::model::{TextureGroup, Uniform};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Compiled {
    pub(crate) surface: Vec<Uniform>,
    pub(crate) nodes: Vec<Uniform>,
    pub(crate) groups: Vec<TextureGroup>,
    pub(crate) frag: String,
    pub(crate) vtx: Vec<String>,
    pub(crate) uv0: bool,
    pub(crate) noise: bool,
    pub(crate) vertex_octaves: bool,
    pub(crate) order: Vec<String>,
    pub(crate) slots: HashMap<&'static str, String>,
}
