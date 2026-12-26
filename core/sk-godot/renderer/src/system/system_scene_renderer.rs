use crate::api::{LoadedScene, SceneRenderer};
use crate::model::RendererError;
use crate::system::{RendererLibrary, SystemLoadedScene};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr::NonNull;

#[derive(Debug)]
pub(crate) struct SystemSceneRenderer {
    library: RendererLibrary,
}

impl SystemSceneRenderer {
    pub(crate) fn new(library: RendererLibrary) -> Self {
        Self { library }
    }
}

impl SceneRenderer for SystemSceneRenderer {
    #[expect(unsafe_code, reason = "ske_scene_create is a C call")]
    fn open_scene(&self, folder: &Path) -> Result<Box<dyn LoadedScene>, RendererError> {
        let operation = "load the scene";
        let path = RendererLibrary::build_c_string(operation, folder.as_os_str().as_bytes())?;
        // SAFETY: the path is a valid C string for the whole call.
        let scene = unsafe { (self.library.create_scene)(path.as_ptr()) };
        let Some(scene) = NonNull::new(scene) else {
            return Err(self.library.build_call_error(operation.to_owned()));
        };
        Ok(Box::new(SystemLoadedScene::new(self.library, scene)))
    }
}
