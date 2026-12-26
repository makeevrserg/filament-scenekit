use crate::api::SceneRenderer;
use crate::model::RendererError;
use std::path::Path;

pub trait RendererLoader: Send + Sync {
    fn load_renderer(&self, library: &Path) -> Result<Box<dyn SceneRenderer>, RendererError>;
}
