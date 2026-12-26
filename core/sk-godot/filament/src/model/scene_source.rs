use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SceneSource {
    pub(crate) manifest: String,
    pub(crate) images: Vec<SourceImage>,
    pub(crate) files: Vec<SourceFile>,
    pub(crate) copies: Vec<SourceCopy>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SourceImage {
    pub(crate) name: String,
    pub(crate) pixels: Arc<ImagePixels>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ImagePixels {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) layout: PixelLayout,
    pub(crate) bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PixelLayout {
    Gray,
    GrayAlpha,
    Rgb,
    Rgba,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SourceFile {
    pub(crate) name: String,
    pub(crate) content: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SourceCopy {
    pub(crate) name: String,
    pub(crate) origin: PathBuf,
}
