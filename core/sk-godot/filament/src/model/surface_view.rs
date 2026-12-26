use sk_godot_renderer::model::{FrameSize, ViewCamera};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SurfaceView {
    pub(crate) camera: ViewCamera,
    pub(crate) size: FrameSize,
}
