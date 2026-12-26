use crate::model::{PreparedScene, SceneCommand, SurfaceView};

pub(crate) struct RenderRequest {
    pub(crate) scene: Option<PreparedScene>,
    pub(crate) commands: Vec<SceneCommand>,
    pub(crate) view: Option<SurfaceView>,
    pub(crate) should_draw: bool,
}
