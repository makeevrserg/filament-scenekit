use crate::curl::model::CurlPaths;
use crate::manifest::model::Manifest;
use crate::math::model::Mat4;
use crate::noise::perlin::Perlin;
use crate::parallel::model::WorkerPool;
use crate::scene::model::{CurlSlotKey, Index};
use std::collections::HashMap;
use std::time::Duration;

pub(crate) struct Context<'a> {
    pub(crate) manifest: &'a Manifest,
    pub(crate) index: &'a Index,
    pub(crate) worlds: &'a [Mat4],
    pub(crate) noise: &'a Perlin,
    pub(crate) workers: &'a WorkerPool,
    pub(crate) time: Duration,
    pub(crate) baked_curls: &'a HashMap<CurlSlotKey, CurlPaths>,
}
