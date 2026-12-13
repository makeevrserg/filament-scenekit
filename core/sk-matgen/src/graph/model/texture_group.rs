#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct TextureGroup {
    pub(crate) sampler: String,
    pub(crate) srgb: bool,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) textures: Vec<u64>,
}
