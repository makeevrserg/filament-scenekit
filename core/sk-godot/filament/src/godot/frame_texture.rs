use godot::builtin::PackedByteArray;
use godot::classes::image::Format;
use godot::classes::{Image, ImageTexture};
use godot::obj::Gd;
use sk_godot_renderer::model::{Frame, FrameSize};

pub(crate) struct FrameTexture {
    texture: Option<Gd<ImageTexture>>,
    size: Option<FrameSize>,
}

impl FrameTexture {
    pub(crate) fn new() -> Self {
        Self {
            texture: None,
            size: None,
        }
    }

    pub(crate) fn upload(&mut self, frame: &Frame) -> Option<Gd<ImageTexture>> {
        let width = i32::try_from(frame.size.width).ok()?;
        let height = i32::try_from(frame.size.height).ok()?;
        let pixels = PackedByteArray::from(frame.rgba.as_slice());
        let image = Image::create_from_data(width, height, false, Format::RGBA8, &pixels)?;
        match &mut self.texture {
            Some(texture) if self.size == Some(frame.size) => texture.update(&image),
            Some(texture) => texture.set_image(&image),
            None => self.texture = ImageTexture::create_from_image(&image),
        }
        self.size = Some(frame.size);
        self.texture.clone()
    }
}
