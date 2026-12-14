#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CurlSlotKey {
    pub(crate) node: usize,
    pub(crate) slot: Option<usize>,
}
