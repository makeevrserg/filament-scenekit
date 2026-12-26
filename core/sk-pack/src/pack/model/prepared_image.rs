use crate::pack::model::ColorSpace;
use crate::pixel::model::Rgba8;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub(crate) struct PreparedImage {
    pub(crate) index: usize,
    pub(crate) uri: String,
    pub(crate) path: PathBuf,
    pub(crate) color_space: ColorSpace,
    pub(crate) pixels: Rgba8,
    pub(crate) rgba8: Vec<u8>,
}
