#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AstcTexture {
    pub(crate) bytes: Vec<u8>,
    pub(crate) rgb_psnr: f64,
    pub(crate) alpha_psnr: Option<f64>,
}
