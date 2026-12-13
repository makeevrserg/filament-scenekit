use crate::frame::model::Baseline;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct FrameWriter<'a> {
    pub(crate) data: &'a mut [u8],
    pub(crate) baseline: Baseline<'a>,
    pub(crate) offset: usize,
    pub(crate) revision: u64,
}
