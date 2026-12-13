use crate::pack::model::ColorSpace;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TextureReport {
    pub(crate) index: usize,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) color_space: ColorSpace,
    pub(crate) rgba8_bytes: usize,
    pub(crate) astc_bytes: usize,
    pub(crate) rgb_psnr: f64,
    pub(crate) alpha_psnr: Option<f64>,
}
