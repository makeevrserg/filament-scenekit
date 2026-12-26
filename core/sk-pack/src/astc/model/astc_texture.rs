use crate::astc::model::AstcBlockSize;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AstcTexture {
    pub(crate) block_size: AstcBlockSize,
    pub(crate) bytes: Vec<u8>,
    pub(crate) rgb_psnr: f64,
    pub(crate) alpha_psnr: Option<f64>,
    pub(crate) fallback_6x6_psnr: Option<f64>,
}
