#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PendingLayer {
    pub(crate) uniform_index: usize,
    pub(crate) group_index: usize,
    pub(crate) texture: u64,
}
