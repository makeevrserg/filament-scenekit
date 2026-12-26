use crate::api::FrameSurface;
use crate::godot::{FrameTexture, ViewportClaim};
use crate::model::{FilamentStartError, SurfaceView};
use crate::util::build_surface_view;
use godot::builtin::Side;
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::node::InternalMode;
use godot::classes::texture_rect::ExpandMode;
use godot::classes::{CanvasLayer, Node3D, SubViewport, TextureRect};
use godot::obj::{Gd, NewAlloc};
use sk_godot_renderer::model::Frame;

pub(crate) struct RunFrameSurface {
    scene: Gd<Node3D>,
    layer: Gd<CanvasLayer>,
    rect: Gd<TextureRect>,
    texture: FrameTexture,
    _claim: ViewportClaim,
}

impl RunFrameSurface {
    pub(crate) fn open(scene: Gd<Node3D>) -> Result<Self, FilamentStartError> {
        let viewport = scene.get_viewport().ok_or(FilamentStartError::Viewport)?;
        let claim = ViewportClaim::take(viewport.upcast(), &scene)?;
        let mut rect = TextureRect::new_alloc();
        rect.set_anchors_preset(LayoutPreset::FULL_RECT);
        rect.set_expand_mode(ExpandMode::IGNORE_SIZE);
        rect.set_mouse_filter(MouseFilter::IGNORE);
        let mut layer = CanvasLayer::new_alloc();
        layer.set_name("_SKFilamentFrame");
        layer.set_layer(Self::LAYER);
        layer.set_visible(false);
        layer.add_child(&rect);
        scene
            .clone()
            .add_child_ex(&layer)
            .force_readable_name(false)
            .internal(InternalMode::FRONT)
            .done();
        Ok(Self {
            scene,
            layer,
            rect,
            texture: FrameTexture::new(),
            _claim: claim,
        })
    }

    fn cover_sub_viewport(&mut self) {
        let viewport = self.layer.get_viewport();
        let Some(viewport) = viewport.and_then(|found| found.try_cast::<SubViewport>().ok()) else {
            return;
        };
        let scale = viewport.get_stretch_transform().scale();
        let drawn = viewport.get_size().to_vector2() / scale;
        let overhang = drawn - viewport.get_visible_rect().size;
        self.rect.set_offset(Side::RIGHT, overhang.x);
        self.rect.set_offset(Side::BOTTOM, overhang.y);
    }

    const LAYER: i32 = -128;
}

impl FrameSurface for RunFrameSurface {
    fn find_view(&self) -> Option<SurfaceView> {
        if !self.scene.is_instance_valid() || !self.scene.is_inside_tree() {
            return None;
        }
        build_surface_view(&self.scene, &self.scene.get_viewport()?)
    }

    fn show_frame(&mut self, frame: &Frame) {
        if !self.layer.is_instance_valid() {
            return;
        }
        if let Some(texture) = self.texture.upload(frame) {
            self.rect.set_texture(&texture);
            self.cover_sub_viewport();
            self.layer.set_visible(true);
        }
    }

    fn hide_frame(&mut self) {
        if self.layer.is_instance_valid() {
            self.layer.set_visible(false);
        }
    }
}

impl Drop for RunFrameSurface {
    fn drop(&mut self) {
        if self.layer.is_instance_valid() {
            self.layer.queue_free();
        }
    }
}
