use crate::api::{RendererLoader, SceneRenderer};
use crate::model::RendererError;
use crate::system::{JavaHost, JavaLibrary, SystemSceneRenderer};
use jni::{jni_sig, jni_str};
use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub struct SystemRendererLoader;

impl SystemRendererLoader {
    fn check_version(host: &JavaHost, library: &Path) -> Result<(), RendererError> {
        let found = host.call("read the version of the Filament renderer", |env| {
            let class = SystemSceneRenderer::CLASS;
            env.get_static_field(class, jni_str!("INTERFACE_VERSION"), jni_sig!("I"))?
                .i()
        })?;
        if found == Self::INTERFACE_VERSION {
            return Ok(());
        }
        Err(RendererError::VersionMismatch {
            path: library.to_path_buf(),
            found,
            expected: Self::INTERFACE_VERSION,
        })
    }

    const INTERFACE_VERSION: i32 = 1;
    const IS_SUPPORTED: bool = cfg!(any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64"),
    ));
}

impl RendererLoader for SystemRendererLoader {
    fn load_renderer(&self, library: &Path) -> Result<Box<dyn SceneRenderer>, RendererError> {
        if !Self::IS_SUPPORTED {
            return Err(RendererError::UnsupportedSystem);
        }
        let java_library = JavaLibrary::new(library);
        if !java_library.path.is_file() {
            return Err(RendererError::LibraryMissing {
                path: java_library.path,
            });
        }
        let host = JavaHost::start(library, &java_library)?;
        Self::check_version(&host, library)?;
        Ok(Box::new(SystemSceneRenderer::new(host)))
    }
}
