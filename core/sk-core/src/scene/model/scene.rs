use crate::binding::model::Bindings;
use crate::effector::model::EffectorCache;
use crate::graph::model::Graph;
use crate::lsystem::model::LSystem;
use crate::manifest::model::Manifest;
use crate::math::model::Mat4;
use crate::noise::perlin::Perlin;
use crate::scene::model::{
    ClonerScratch, CurlSlotKey, DatablockChannel, DatablockScale, Dirty, GeneratorOutput, Prepared,
};
use crate::statemachine::model::{Machine, SceneEvent};
use crate::value::model::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone)]
pub struct Scene {
    pub(crate) prepared: Arc<Prepared>,
    pub(crate) manifest: Manifest,
    pub(crate) doc: Vec<Option<Value>>,
    pub(crate) rest: Vec<Option<Value>>,
    pub(crate) values: Vec<Option<Value>>,
    pub(crate) previous: Vec<Option<Value>>,
    pub(crate) changed: Vec<bool>,
    pub(crate) object_dirty: Vec<bool>,
    pub(crate) dirty: Dirty,
    pub(crate) primed: bool,
    pub(crate) machine: Machine,
    pub(crate) graph: Graph,
    pub(crate) bindings: Bindings,
    pub(crate) events: Vec<SceneEvent>,
    pub(crate) noise: Perlin,
    pub(crate) time: Duration,
    pub(crate) pending_steps: f64,
    pub(crate) steps: u64,
    pub(crate) worlds: Vec<Mat4>,
    pub(crate) node_visible: Vec<u8>,
    pub(crate) generators: Vec<GeneratorOutput>,
    pub(crate) cloner_scratch: ClonerScratch,
    pub(crate) curl_paths: HashMap<CurlSlotKey, EffectorCache>,
    pub(crate) motion_datablocks: Vec<String>,
    pub(crate) is_motion_refresh: bool,
    pub(crate) lsystems: HashMap<String, LSystem>,
    pub(crate) datablock_channels: Vec<DatablockChannel>,
    pub(crate) datablock_scales: Vec<DatablockScale>,
    pub(crate) node_scales: Vec<Option<usize>>,
}
