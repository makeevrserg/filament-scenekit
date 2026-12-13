use crate::lsystem::model::{Frame, Path};

#[derive(Debug, Clone)]
pub(crate) struct Drawing {
    pub(crate) frames: Vec<Frame>,
    pub(crate) paths: Vec<Path>,
    pub(crate) length: f32,
    pub(crate) branches: Vec<Branch>,
    pub(crate) routes: Routes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Branch {
    pub(crate) parent: u32,
    pub(crate) at: u32,
    pub(crate) spawned: u32,
    pub(crate) drawn: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct Routes {
    pub(crate) low: Vec<f32>,
    pub(crate) first: Vec<u32>,
    pub(crate) high: Vec<f32>,
    pub(crate) weight: Vec<u32>,
    pub(crate) sum: Vec<u32>,
    pub(crate) last: Vec<i32>,
    pub(crate) run: Vec<f32>,
}
