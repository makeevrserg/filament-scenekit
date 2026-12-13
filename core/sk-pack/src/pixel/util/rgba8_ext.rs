use crate::pixel::model::Rgba8;
use crate::pixel::util::BYTES_PER_PIXEL;

impl Rgba8 {
    pub(crate) fn has_alpha(&self) -> bool {
        let (pixels, _) = self.pixels.as_chunks::<BYTES_PER_PIXEL>();
        pixels.iter().any(|pixel| pixel[3] != u8::MAX)
    }
}
