use crate::model::RendererError;
use jni::JavaVM;
use jni::sys;
#[cfg(unix)]
use libloading::os::unix::{Library, RTLD_GLOBAL, RTLD_NOW};
#[cfg(windows)]
use libloading::os::windows::{
    LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, Library,
};
use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::mem;
use std::path::{Path, PathBuf};
use std::ptr;

type FindJavaVms = unsafe extern "system" fn(*mut *mut sys::JavaVM, i32, *mut i32) -> i32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct JavaLibrary {
    pub(crate) path: PathBuf,
}

impl JavaLibrary {
    pub(crate) fn new(renderer: &Path) -> Self {
        let folder = if cfg!(windows) { "bin" } else { "lib" };
        let path = renderer
            .join("runtime")
            .join(folder)
            .join("server")
            .join(format!("{DLL_PREFIX}jvm{DLL_SUFFIX}"));
        Self { path }
    }

    #[cfg(unix)]
    #[expect(unsafe_code, reason = "dlsym is a C call")]
    fn find_query() -> Option<FindJavaVms> {
        // SAFETY: the symbol is the invocation function of the JNI specification, which has this
        // signature in every Java runtime.
        let symbol = unsafe { Library::this().get::<FindJavaVms>(Self::QUERY) };
        symbol.ok().map(|query| *query)
    }

    #[cfg(windows)]
    #[expect(unsafe_code, reason = "GetProcAddress is a C call")]
    fn find_query() -> Option<FindJavaVms> {
        let image = Library::open_already_loaded("jvm.dll").ok()?;
        // SAFETY: the symbol is the invocation function of the JNI specification, which has this
        // signature in every Java runtime.
        let symbol = unsafe { image.get::<FindJavaVms>(Self::QUERY) };
        symbol.ok().map(|query| *query)
    }

    #[expect(unsafe_code, reason = "JNI_GetCreatedJavaVMs is a C call")]
    pub(crate) fn find_running_vm() -> Option<JavaVM> {
        let query = Self::find_query()?;
        let mut vm = ptr::null_mut();
        let mut count = 0;
        // SAFETY: the buffer holds the one machine a process can have, and its length is passed.
        let status = unsafe { query(&raw mut vm, 1, &raw mut count) };
        if status != sys::JNI_OK || count == 0 || vm.is_null() {
            return None;
        }
        // SAFETY: the pointer is the running machine, which is never destroyed.
        Some(unsafe { JavaVM::from_raw(vm) })
    }

    fn build_rejection(&self, error: &libloading::Error) -> RendererError {
        RendererError::LibraryRejected {
            path: self.path.clone(),
            message: error.to_string(),
        }
    }

    #[cfg(unix)]
    #[expect(unsafe_code, reason = "dlopen is a C call")]
    pub(crate) fn load(&self) -> Result<(), RendererError> {
        // SAFETY: the image is the Java runtime of the addon. RTLD_GLOBAL lets a reloaded extension
        // find the machine that already runs in the process.
        let image = unsafe { Library::open(Some(&self.path), RTLD_NOW | RTLD_GLOBAL) }
            .map_err(|error| self.build_rejection(&error))?;
        mem::forget(image);
        Ok(())
    }

    #[cfg(windows)]
    #[expect(unsafe_code, reason = "LoadLibraryExW is a C call")]
    pub(crate) fn load(&self) -> Result<(), RendererError> {
        let folder = self.path.ancestors().nth(2).unwrap_or(&self.path);
        let c_runtimes = Self::C_RUNTIMES.map(|name| folder.join(name));
        let images = c_runtimes.iter().filter(|path| path.is_file());
        for path in images.chain([&self.path]) {
            let flags = LOAD_LIBRARY_SEARCH_DEFAULT_DIRS | LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR;
            // SAFETY: the images are the Java runtime of the addon and the C runtime it ships.
            let image = unsafe { Library::load_with_flags(path, flags) }
                .map_err(|error| self.build_rejection(&error))?;
            mem::forget(image);
        }
        Ok(())
    }

    const QUERY: &[u8] = b"JNI_GetCreatedJavaVMs\0";
    #[cfg(windows)]
    const C_RUNTIMES: [&str; 3] = ["vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll"];
}
