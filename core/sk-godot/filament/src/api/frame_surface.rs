use crate::model::SurfaceView;
use sk_godot_renderer::model::Frame;

pub(crate) trait FrameSurface {
    fn find_view(&self) -> Option<SurfaceView>;

    fn show_frame(&mut self, frame: &Frame);

    fn hide_frame(&mut self);
}
