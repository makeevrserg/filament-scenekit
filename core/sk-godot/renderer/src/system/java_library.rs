use crate::model::RendererError;
use crate::system::CreateJavaVm;
use jni::JavaVM;
use jni::sys;
#[cfg(unix)]
use libloading::os::unix::{Library, RTLD_GLOBAL, RTLD_NOW};
#[cfg(windows)]
use libloading::os::windows::{
    LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, Library,
};
use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::fmt::Display;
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

    pub(crate) fn build_rejection(&self, error: &dyn Display) -> RendererError {
        RendererError::LibraryRejected {
            path: self.path.clone(),
            message: error.to_string(),
        }
    }

    #[cfg(unix)]
    #[expect(unsafe_code, reason = "dlopen is a C call")]
    fn load_image(path: &Path) -> Result<Library, libloading::Error> {
        // SAFETY: the image is the Java runtime of the addon. RTLD_GLOBAL lets a reloaded extension
        // find the machine that already runs in the process.
        unsafe { Library::open(Some(path), RTLD_NOW | RTLD_GLOBAL) }
    }

    #[cfg(windows)]
    #[expect(unsafe_code, reason = "LoadLibraryExW is a C call")]
    fn load_image(path: &Path) -> Result<Library, libloading::Error> {
        let load = |path: &Path| {
            let flags = LOAD_LIBRARY_SEARCH_DEFAULT_DIRS | LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR;
            // SAFETY: the images are the Java runtime of the addon and the C runtime it ships.
            unsafe { Library::load_with_flags(path, flags) }
        };
        let folder = path.ancestors().nth(2).unwrap_or(path);
        let c_runtimes = Self::C_RUNTIMES.map(|name| folder.join(name));
        for path in c_runtimes.iter().filter(|path| path.is_file()) {
            mem::forget(load(path)?);
        }
        load(path)
    }

    #[expect(unsafe_code, reason = "a symbol of a C library is looked up")]
    pub(crate) fn load(&self) -> Result<CreateJavaVm, RendererError> {
        let image = Self::load_image(&self.path).map_err(|error| self.build_rejection(&error))?;
        // SAFETY: the symbol is the invocation function of the JNI specification, which has this
        // signature in every Java runtime.
        let create_vm = unsafe { image.get::<CreateJavaVm>(Self::CREATE) }
            .map(|symbol| *symbol)
            .map_err(|error| self.build_rejection(&error))?;
        mem::forget(image);
        Ok(create_vm)
    }

    const QUERY: &[u8] = b"JNI_GetCreatedJavaVMs\0";
    const CREATE: &[u8] = b"JNI_CreateJavaVM\0";
    #[cfg(windows)]
    const C_RUNTIMES: [&str; 3] = ["vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll"];
}
