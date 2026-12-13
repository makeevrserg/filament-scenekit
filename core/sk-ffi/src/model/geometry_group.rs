#[derive(Debug, Clone, PartialEq, Eq, Hash, uniffi::Record)]
pub struct GeometryGroup {
    pub material: Option<String>,
    pub index_start: u32,
    pub index_count: u32,
}
