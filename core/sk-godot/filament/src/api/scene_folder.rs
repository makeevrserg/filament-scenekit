use std::path::Path;

pub(crate) trait SceneFolder: Send + Sync {
    fn as_path(&self) -> &Path;
}
