use crate::api::{RendererLoader, SceneRenderer};
use crate::model::RendererError;
use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub struct SystemRendererLoader;

impl RendererLoader for SystemRendererLoader {
    fn load_renderer(&self, _library: &Path) -> Result<Box<dyn SceneRenderer>, RendererError> {
        Err(RendererError::UnsupportedSystem)
    }
}
