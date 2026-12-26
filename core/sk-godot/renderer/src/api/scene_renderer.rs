use crate::api::LoadedScene;
use crate::model::RendererError;
use std::path::Path;

pub trait SceneRenderer: Send + Sync {
    fn open_scene(&self, folder: &Path) -> Result<Box<dyn LoadedScene>, RendererError>;
}
