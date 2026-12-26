use crate::api::{RendererLoader, SceneRenderer};
use crate::model::RendererError;
use crate::system::{JavaHost, JavaLibrary, SystemSceneRenderer};
use jni::{jni_sig, jni_str};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct SystemRendererLoader {
    cache: PathBuf,
}

impl SystemRendererLoader {
    pub fn new(cache: PathBuf) -> Self {
        Self { cache }
    }

    fn find_missing_part(library: &Path, java_library: &JavaLibrary) -> Option<PathBuf> {
        let modules = library.join("runtime").join("lib").join("modules");
        let files = [java_library.path.clone(), modules];
        let folders = ["jars", "natives"].map(|name| library.join(name));
        let missing_file = files.into_iter().find(|path| !path.is_file());
        missing_file.or_else(|| folders.into_iter().find(|path| !path.is_dir()))
    }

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
        if let Some(path) = Self::find_missing_part(library, &java_library) {
            return Err(RendererError::LibraryMissing { path });
        }
        let host = JavaHost::start(library, &java_library, &self.cache)?;
        Self::check_version(&host, library)?;
        Ok(Box::new(SystemSceneRenderer::new(host)))
    }
}
