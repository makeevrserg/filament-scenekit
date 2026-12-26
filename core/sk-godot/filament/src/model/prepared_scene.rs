use crate::api::SceneFolder;
use sk_godot_renderer::api::SceneRenderer;

pub(crate) struct PreparedScene {
    pub(crate) generation: u64,
    pub(crate) renderer: Box<dyn SceneRenderer>,
    pub(crate) folder: Box<dyn SceneFolder>,
    pub(crate) cleanup_warning: Option<String>,
}
