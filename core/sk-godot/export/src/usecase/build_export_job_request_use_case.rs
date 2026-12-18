use crate::model::{ExportJobRequest, ToolResolution};
use godot::builtin::GString;
use godot::classes::ProjectSettings;
use godot::obj::{Gd, Singleton};
use std::path::PathBuf;

pub(crate) struct BuildExportJobRequestUseCase {
    project_settings: Gd<ProjectSettings>,
}

impl BuildExportJobRequestUseCase {
    pub(crate) fn new() -> Self {
        Self {
            project_settings: ProjectSettings::singleton(),
        }
    }

    fn build_global_path(&self, path: &GString) -> PathBuf {
        let global = self.project_settings.globalize_path(path);
        PathBuf::from(global.to_string())
    }

    pub(crate) fn invoke(
        &self,
        dir: &GString,
        bundle_path: &GString,
        matc: ToolResolution,
        basisu: ToolResolution,
    ) -> ExportJobRequest {
        let bundle_path = if bundle_path.is_empty() {
            None
        } else {
            Some(self.build_global_path(bundle_path))
        };
        ExportJobRequest {
            dir: self.build_global_path(dir),
            bundle_path,
            matc,
            basisu,
        }
    }
}
