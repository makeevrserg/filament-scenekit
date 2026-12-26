use crate::api::SceneFolder;
use std::fs::File;
use std::path::Path;
use tempfile::TempDir;

#[derive(Debug)]
pub(crate) struct FileSceneFolder {
    _lock: File,
    dir: TempDir,
}

impl FileSceneFolder {
    pub(crate) fn new(lock: File, dir: TempDir) -> Self {
        Self { _lock: lock, dir }
    }
}

impl SceneFolder for FileSceneFolder {
    fn as_path(&self) -> &Path {
        self.dir.path()
    }
}
