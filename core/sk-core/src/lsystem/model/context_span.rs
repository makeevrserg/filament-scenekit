#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ContextSpan {
    pub(crate) start: u32,
    pub(crate) len: u32,
}
