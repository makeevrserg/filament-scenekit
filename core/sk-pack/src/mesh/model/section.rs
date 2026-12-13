#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Section {
    pub(crate) offset: u32,
    pub(crate) length: u32,
}
