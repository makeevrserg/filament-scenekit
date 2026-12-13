use crate::graph::model::{PendingLayer, TextureGroup, Uniform};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub(crate) struct GraphState<'a> {
    pub(crate) nodes: &'a Map<String, Value>,
    pub(crate) manifest: &'a Value,
    pub(crate) root: Option<&'a Path>,
    pub(crate) order: Vec<String>,
    pub(crate) indices: HashMap<String, usize>,
    pub(crate) seen: HashSet<String>,
    pub(crate) uniforms: Vec<Uniform>,
    pub(crate) code: Vec<String>,
    pub(crate) vtx: Vec<String>,
    pub(crate) vtx_count: usize,
    pub(crate) groups: Vec<TextureGroup>,
    pub(crate) pending: Vec<PendingLayer>,
    pub(crate) uv0: bool,
    pub(crate) noise: bool,
    pub(crate) vertex_octaves: bool,
    pub(crate) warnings: &'a mut Vec<String>,
}
