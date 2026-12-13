use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct LSystemTrack {
    pub(crate) rows: Range<usize>,
    pub(crate) params: Option<PulseParams>,
    pub(crate) epoch: u64,
    pub(crate) revision: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PulseParams {
    pub(crate) count: u32,
    pub(crate) capacity: u32,
    pub(crate) length: f32,
    pub(crate) tail: f32,
    pub(crate) spread: f32,
}
