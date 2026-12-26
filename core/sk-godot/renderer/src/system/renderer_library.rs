use crate::model::RendererError;
use std::ffi::{CStr, CString, c_char, c_void};
use std::mem;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr::NonNull;

type AbiVersion = unsafe extern "C" fn() -> u32;
type LastError = unsafe extern "C" fn() -> *const c_char;
type CreateScene = unsafe extern "C" fn(*const c_char) -> *mut c_void;
type DestroyScene = unsafe extern "C" fn(*mut c_void);
type SetBool = unsafe extern "C" fn(*mut c_void, *const c_char, bool) -> i32;
type SetNumber = unsafe extern "C" fn(*mut c_void, *const c_char, f64) -> i32;
type SetText = unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char) -> i32;
type FireTrigger = unsafe extern "C" fn(*mut c_void, *const c_char) -> i32;
type SetCamera = unsafe extern "C" fn(*mut c_void, *const f32, *const f64, f64, f64) -> i32;
type StepScene = unsafe extern "C" fn(*mut c_void, f32) -> i32;
type RenderScene = unsafe extern "C" fn(*mut c_void, u32, u32, *mut u8, usize) -> i32;

#[derive(Debug, Clone, Copy)]
pub(crate) struct RendererLibrary {
    last_error: LastError,
    pub(crate) create_scene: CreateScene,
    pub(crate) destroy_scene: DestroyScene,
    pub(crate) set_bool: SetBool,
    pub(crate) set_number: SetNumber,
    pub(crate) set_text: SetText,
    pub(crate) fire_trigger: FireTrigger,
    pub(crate) set_camera: SetCamera,
    pub(crate) step_scene: StepScene,
    pub(crate) render_scene: RenderScene,
}

impl RendererLibrary {
    #[expect(unsafe_code, reason = "dlopen is a C call")]
    fn open_image(path: &Path) -> Result<(), RendererError> {
        let name = Self::build_c_string("load the renderer", path.as_os_str().as_bytes())?;
        // SAFETY: the name is a valid C string. The image is never closed, because dlclose does not
        // unload Swift code. RTLD_GLOBAL lets a later load find the image that is already here: a
        // replaced file would open as a second copy of the same classes.
        let handle = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_GLOBAL) };
        if handle.is_null() {
            return Err(Self::build_rejection(path));
        }
        Ok(())
    }

    #[expect(unsafe_code, reason = "dlsym is a C call")]
    fn find_symbol(path: &Path, name: &CStr) -> Result<NonNull<c_void>, RendererError> {
        // SAFETY: the name is a C string, and RTLD_DEFAULT searches the images of the process.
        let symbol = unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) };
        NonNull::new(symbol).ok_or_else(|| Self::build_rejection(path))
    }

    #[expect(unsafe_code, reason = "dlerror is a C call")]
    fn build_rejection(path: &Path) -> RendererError {
        // SAFETY: dlerror takes nothing, and its text on macOS belongs to the calling thread.
        let text = unsafe { libc::dlerror() };
        RendererError::LibraryRejected {
            path: path.to_path_buf(),
            message: Self::read_message(text),
        }
    }

    #[expect(unsafe_code, reason = "dlsym and the version function of the renderer are C calls")]
    pub(crate) fn load(path: &Path) -> Result<Self, RendererError> {
        if Self::find_symbol(path, c"ske_abi_version").is_err() {
            Self::open_image(path)?;
        }
        let version_symbol = Self::find_symbol(path, c"ske_abi_version")?;
        // SAFETY: every version of the renderer exports ske_abi_version with this signature.
        let read_version =
            unsafe { mem::transmute::<NonNull<c_void>, AbiVersion>(version_symbol) };
        // SAFETY: the function takes nothing and the image is never closed.
        let found = unsafe { read_version() };
        if found != Self::ABI_VERSION {
            return Err(RendererError::VersionMismatch {
                path: path.to_path_buf(),
                found,
                expected: Self::ABI_VERSION,
            });
        }
        let last_error = Self::find_symbol(path, c"ske_last_error")?;
        let create_scene = Self::find_symbol(path, c"ske_scene_create")?;
        let destroy_scene = Self::find_symbol(path, c"ske_scene_destroy")?;
        let set_bool = Self::find_symbol(path, c"ske_scene_set_bool")?;
        let set_number = Self::find_symbol(path, c"ske_scene_set_number")?;
        let set_text = Self::find_symbol(path, c"ske_scene_set_text")?;
        let fire_trigger = Self::find_symbol(path, c"ske_scene_fire")?;
        let set_camera = Self::find_symbol(path, c"ske_scene_set_camera")?;
        let step_scene = Self::find_symbol(path, c"ske_scene_step")?;
        let render_scene = Self::find_symbol(path, c"ske_scene_render")?;
        // SAFETY: the version matches, so each symbol has the signature of its field in
        // scenekit-swift/Sources/SceneKitEmbed/EmbedAbi.swift.
        let library = unsafe {
            Self {
                last_error: mem::transmute::<NonNull<c_void>, LastError>(last_error),
                create_scene: mem::transmute::<NonNull<c_void>, CreateScene>(create_scene),
                destroy_scene: mem::transmute::<NonNull<c_void>, DestroyScene>(destroy_scene),
                set_bool: mem::transmute::<NonNull<c_void>, SetBool>(set_bool),
                set_number: mem::transmute::<NonNull<c_void>, SetNumber>(set_number),
                set_text: mem::transmute::<NonNull<c_void>, SetText>(set_text),
                fire_trigger: mem::transmute::<NonNull<c_void>, FireTrigger>(fire_trigger),
                set_camera: mem::transmute::<NonNull<c_void>, SetCamera>(set_camera),
                step_scene: mem::transmute::<NonNull<c_void>, StepScene>(step_scene),
                render_scene: mem::transmute::<NonNull<c_void>, RenderScene>(render_scene),
            }
        };
        Ok(library)
    }

    #[expect(unsafe_code, reason = "the message is a C string")]
    fn read_message(text: *const c_char) -> String {
        if text.is_null() {
            return "no reason given".to_owned();
        }
        // SAFETY: dlerror and ske_last_error return a C string that lives until the next call on
        // this thread, and the text is copied before that call.
        unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned()
    }

    pub(crate) fn build_c_string(operation: &str, text: &[u8]) -> Result<CString, RendererError> {
        CString::new(text).map_err(|error| RendererError::CallFailed {
            operation: operation.to_owned(),
            message: error.to_string(),
        })
    }

    #[expect(unsafe_code, reason = "ske_last_error is a C call")]
    pub(crate) fn build_call_error(&self, operation: String) -> RendererError {
        // SAFETY: the function takes nothing and the image is never closed.
        let text = unsafe { (self.last_error)() };
        RendererError::CallFailed {
            operation,
            message: Self::read_message(text),
        }
    }

    const ABI_VERSION: u32 = 2;
}
