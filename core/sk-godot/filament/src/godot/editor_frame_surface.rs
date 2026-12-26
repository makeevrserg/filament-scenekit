use crate::api::FrameSurface;
use crate::godot::{FrameTexture, ViewportClaim};
use crate::model::{FilamentStartError, SurfaceView};
use crate::util::build_surface_view;
use godot::builtin::{Rect2, Rid, Vector2};
use godot::classes::canvas_item_material::BlendMode;
use godot::classes::{
    CanvasItemMaterial, EditorInterface, ImageTexture, Material, Node3D, RenderingServer,
    SubViewport, SubViewportContainer,
};
use godot::obj::{Gd, NewGd, Singleton};
use sk_godot_renderer::model::Frame;

pub(crate) struct EditorFrameSurface {
    scene: Gd<Node3D>,
    viewport: Gd<SubViewport>,
    container: Gd<SubViewportContainer>,
    texture: FrameTexture,
    shown: Option<ShownFrame>,
    _claim: ViewportClaim,
}

impl EditorFrameSurface {
    pub(crate) fn find_viewport() -> Option<Gd<SubViewport>> {
        EditorInterface::singleton().get_editor_viewport_3d()
    }

    pub(crate) fn open(scene: Gd<Node3D>) -> Result<Self, FilamentStartError> {
        let viewport = Self::find_viewport().ok_or(FilamentStartError::Viewport)?;
        let container = viewport
            .get_parent()
            .and_then(|parent| parent.try_cast::<SubViewportContainer>().ok())
            .ok_or(FilamentStartError::Viewport)?;
        let claim = ViewportClaim::take(viewport.clone().upcast(), &scene)?;
        Ok(Self {
            scene,
            viewport,
            container,
            texture: FrameTexture::new(),
            shown: None,
            _claim: claim,
        })
    }

    fn start_showing(&mut self) -> ShownFrame {
        let mut server = RenderingServer::singleton();
        let item = server.canvas_item_create();
        server.canvas_item_set_parent(item, self.container.get_canvas_item());
        server.canvas_item_set_draw_behind_parent(item, true);
        let shown = ShownFrame {
            item,
            material: self.container.get_material(),
            is_transparent: self.viewport.has_transparent_background(),
        };
        let mut blending = CanvasItemMaterial::new_gd();
        blending.set_blend_mode(BlendMode::PREMULT_ALPHA);
        self.container.set_material(&blending);
        self.viewport.set_transparent_background(true);
        shown
    }

    fn draw_texture(&self, item: Rid, texture: &Gd<ImageTexture>) {
        let mut server = RenderingServer::singleton();
        server.canvas_item_clear(item);
        let area = Rect2::new(Vector2::ZERO, self.container.get_size());
        server.canvas_item_add_texture_rect(item, area, texture.get_rid());
    }
}

impl FrameSurface for EditorFrameSurface {
    fn find_view(&self) -> Option<SurfaceView> {
        let is_open = self.scene.is_instance_valid()
            && self.scene.is_inside_tree()
            && self.container.is_instance_valid()
            && self.container.is_visible_in_tree();
        if !is_open {
            return None;
        }
        build_surface_view(&self.scene, &self.viewport.clone().upcast())
    }

    fn show_frame(&mut self, frame: &Frame) {
        if !self.container.is_instance_valid() {
            return;
        }
        let Some(texture) = self.texture.upload(frame) else {
            return;
        };
        let shown = self.shown.take().unwrap_or_else(|| self.start_showing());
        self.draw_texture(shown.item, &texture);
        self.shown = Some(shown);
    }

    fn hide_frame(&mut self) {
        let Some(shown) = self.shown.take() else {
            return;
        };
        RenderingServer::singleton().free_rid(shown.item);
        if self.container.is_instance_valid() {
            self.container.set_material(shown.material.as_ref());
            self.viewport
                .set_transparent_background(shown.is_transparent);
        }
    }
}

impl Drop for EditorFrameSurface {
    fn drop(&mut self) {
        self.hide_frame();
    }
}

struct ShownFrame {
    item: Rid,
    material: Option<Gd<Material>>,
    is_transparent: bool,
}
