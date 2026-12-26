pub mod api {
    pub use loaded_scene::LoadedScene;
    pub use renderer_loader::RendererLoader;
    pub use scene_renderer::SceneRenderer;
    mod loaded_scene;
    mod renderer_loader;
    mod scene_renderer;
}

pub mod model {
    pub use binding_value::BindingValue;
    pub use frame::Frame;
    pub use frame_size::FrameSize;
    pub use renderer_error::RendererError;
    pub use view_camera::ViewCamera;
    mod binding_value;
    mod frame;
    mod frame_size;
    mod renderer_error;
    mod view_camera;
}

pub mod system {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub use renderer_loader_macos::SystemRendererLoader;
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    pub use renderer_loader_unsupported::SystemRendererLoader;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub(crate) use renderer_library::RendererLibrary;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub(crate) use system_loaded_scene::SystemLoadedScene;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub(crate) use system_scene_renderer::SystemSceneRenderer;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    mod renderer_library;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    mod renderer_loader_macos;
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    mod renderer_loader_unsupported;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    mod system_loaded_scene;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    mod system_scene_renderer;
}

pub mod util {
    pub use renderer_library_path::resolve_renderer_library;
    mod renderer_library_path;
}
