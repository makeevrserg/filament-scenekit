#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BundleCompression {
    Raw,
    Zstd,
}
