use crate::model::SceneSource;
use sk_godot_export::model::ToolResolution;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub(crate) struct PrepareRequest {
    pub(crate) generation: u64,
    pub(crate) source: SceneSource,
    pub(crate) compiler: ToolResolution,
    pub(crate) renderer_library: PathBuf,
    pub(crate) cancel: Arc<AtomicBool>,
}
