#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExportedNode {
    pub(crate) kind: String,
    pub(crate) uid: String,
    pub(crate) index: usize,
    pub(crate) id: Option<String>,
}
