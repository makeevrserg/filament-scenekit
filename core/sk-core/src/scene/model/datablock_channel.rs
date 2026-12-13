#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct DatablockChannel {
    pub(crate) channel: usize,
    pub(crate) datablock: usize,
    pub(crate) scale: usize,
}
