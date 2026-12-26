use crate::astc::model::AstcBlockSize;
use crate::pack::model::ColorSpace;
use sk_core::audit::model::TextureFinding;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TextureReport {
    pub(crate) index: usize,
    pub(crate) uri: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) color_space: ColorSpace,
    pub(crate) block_size: AstcBlockSize,
    pub(crate) rgba8_bytes: usize,
    pub(crate) astc_bytes: usize,
    pub(crate) rgb_psnr: f64,
    pub(crate) alpha_psnr: Option<f64>,
    pub(crate) findings: Vec<TextureFinding>,
    pub(crate) astc_6x6_fallback_psnr: Option<f64>,
}
