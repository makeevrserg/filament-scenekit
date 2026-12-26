use crate::api::{RendererLoader, SceneRenderer};
use crate::model::RendererError;
use crate::system::{RendererLibrary, SystemSceneRenderer};
use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub struct SystemRendererLoader;

impl RendererLoader for SystemRendererLoader {
    fn load_renderer(&self, library: &Path) -> Result<Box<dyn SceneRenderer>, RendererError> {
        if !library.is_file() {
            return Err(RendererError::LibraryMissing {
                path: library.to_path_buf(),
            });
        }
        let library = RendererLibrary::load(library)?;
        Ok(Box::new(SystemSceneRenderer::new(library)))
    }
}
