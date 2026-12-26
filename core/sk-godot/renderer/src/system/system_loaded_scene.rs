use crate::api::LoadedScene;
use crate::model::{BindingValue, Frame, FrameSize, RendererError, ViewCamera};
use crate::system::RendererLibrary;
use std::ffi::c_void;
use std::ptr::NonNull;
use std::time::Duration;

#[derive(Debug)]
pub(crate) struct SystemLoadedScene {
    library: RendererLibrary,
    scene: NonNull<c_void>,
}

impl SystemLoadedScene {
    pub(crate) fn new(library: RendererLibrary, scene: NonNull<c_void>) -> Self {
        Self { library, scene }
    }

    fn check_status(&self, status: i32, operation: String) -> Result<(), RendererError> {
        if status == 0 {
            return Ok(());
        }
        Err(self.library.build_call_error(operation))
    }

    const BYTES_PER_PIXEL: usize = 4;
}

impl LoadedScene for SystemLoadedScene {
    #[expect(unsafe_code, reason = "the binding functions of the renderer are C calls")]
    fn set_binding(&self, id: &str, value: &BindingValue) -> Result<(), RendererError> {
        let operation = format!("set the binding {id}");
        let name = RendererLibrary::build_c_string(&operation, id.as_bytes())?;
        let scene = self.scene.as_ptr();
        let status = match value {
            // SAFETY: the scene lives until drop and the name is a valid C string.
            BindingValue::Bool(flag) => unsafe {
                (self.library.set_bool)(scene, name.as_ptr(), *flag)
            },
            // SAFETY: the scene lives until drop and the name is a valid C string.
            BindingValue::Number(number) => unsafe {
                (self.library.set_number)(scene, name.as_ptr(), *number)
            },
            BindingValue::Text(text) => {
                let text = RendererLibrary::build_c_string(&operation, text.as_bytes())?;
                // SAFETY: the scene lives until drop, the name and the text are valid C strings.
                unsafe { (self.library.set_text)(scene, name.as_ptr(), text.as_ptr()) }
            }
        };
        self.check_status(status, operation)
    }

    #[expect(unsafe_code, reason = "ske_scene_fire is a C call")]
    fn fire_trigger(&self, id: &str) -> Result<(), RendererError> {
        let operation = format!("fire the trigger {id}");
        let name = RendererLibrary::build_c_string(&operation, id.as_bytes())?;
        // SAFETY: the scene lives until drop and the name is a valid C string.
        let status = unsafe { (self.library.fire_trigger)(self.scene.as_ptr(), name.as_ptr()) };
        self.check_status(status, operation)
    }

    #[expect(unsafe_code, reason = "ske_scene_set_camera is a C call")]
    fn set_camera(&self, camera: &ViewCamera) -> Result<(), RendererError> {
        let ViewCamera {
            model,
            projection,
            near,
            far,
        } = camera;
        // SAFETY: the scene lives until drop, and each matrix has the 16 numbers the call reads.
        let status = unsafe {
            (self.library.set_camera)(
                self.scene.as_ptr(),
                model.as_ptr(),
                projection.as_ptr(),
                *near,
                *far,
            )
        };
        self.check_status(status, "set the camera".to_owned())
    }

    #[expect(unsafe_code, reason = "ske_scene_step is a C call")]
    fn advance(&self, elapsed: Duration) -> Result<(), RendererError> {
        // SAFETY: the scene lives until drop.
        let status =
            unsafe { (self.library.step_scene)(self.scene.as_ptr(), elapsed.as_secs_f32()) };
        self.check_status(status, "advance the scene".to_owned())
    }

    #[expect(unsafe_code, reason = "ske_scene_render is a C call")]
    fn render_frame(&self, size: FrameSize) -> Result<Frame, RendererError> {
        let FrameSize { width, height } = size;
        let length = width as usize * height as usize * Self::BYTES_PER_PIXEL;
        let mut rgba = vec![0_u8; length];
        let target = rgba.as_mut_ptr();
        // SAFETY: the scene lives until drop, and the target has the length passed with it.
        let status = unsafe {
            (self.library.render_scene)(self.scene.as_ptr(), width, height, target, length)
        };
        self.check_status(status, format!("draw a {width}x{height} frame"))?;
        Ok(Frame { size, rgba })
    }
}

impl Drop for SystemLoadedScene {
    #[expect(unsafe_code, reason = "ske_scene_destroy is a C call")]
    fn drop(&mut self) {
        // SAFETY: the scene comes from ske_scene_create and is destroyed only here.
        unsafe { (self.library.destroy_scene)(self.scene.as_ptr()) };
    }
}

// SAFETY: the renderer runs every call on its own thread, one after another, so the scene can move
// between threads.
#[expect(unsafe_code, reason = "the scene pointer belongs to the thread of the renderer")]
unsafe impl Send for SystemLoadedScene {}

// SAFETY: the renderer runs every call on its own thread, one after another, so shared calls do not
// overlap.
#[expect(unsafe_code, reason = "the scene pointer belongs to the thread of the renderer")]
unsafe impl Sync for SystemLoadedScene {}
