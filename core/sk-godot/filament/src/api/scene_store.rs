use crate::api::SceneFolder;
use crate::model::{SceneSource, SceneStoreError};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

pub(crate) trait SceneStore: Send + Sync {
    fn write_scene(
        &self,
        source: &SceneSource,
        cancel: &AtomicBool,
    ) -> Result<Box<dyn SceneFolder>, SceneStoreError>;

    fn resolve_material_cache(&self) -> PathBuf;

    fn remove_unused_files(&self) -> Result<(), SceneStoreError>;
}
