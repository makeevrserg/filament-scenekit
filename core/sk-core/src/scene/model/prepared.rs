use crate::curl::model::CurlPaths;
use crate::graph::model::Graph;
use crate::manifest::model::Manifest;
use crate::parallel::model::WorkerPool;
use crate::scene::model::{CurlSlotKey, Index, Plan};
use crate::statemachine::model::{Machine, SceneEvent};
use crate::timeline::model::Channels;
use crate::value::model::Value;
use std::collections::HashMap;

pub struct Prepared {
    pub(crate) manifest: Manifest,
    pub(crate) channels: Channels,
    pub(crate) base_values: Vec<Option<Value>>,
    pub(crate) machine: Machine,
    pub(crate) graph: Graph,
    pub(crate) events: Vec<SceneEvent>,
    pub(crate) index: Index,
    pub(crate) plan: Plan,
    pub(crate) workers: WorkerPool,
    pub(crate) baked_curls: HashMap<CurlSlotKey, CurlPaths>,
}
