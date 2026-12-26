#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RendererStatus {
    Preparing,
    Updating,
    Showing,
    Failed { reason: String },
}
