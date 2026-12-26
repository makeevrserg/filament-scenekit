#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Rgba8 {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) pixels: Vec<u8>,
    pub(crate) has_source_alpha: bool,
}
