use crate::model::{ExportJobRequest, ToolResolution};
use crate::util::read_current_bindings;
use godot::builtin::{GString, VarDictionary};
use godot::classes::ProjectSettings;
use godot::obj::{Gd, Singleton};
use sk_godot_renderer::util::{resolve_cache_root, resolve_renderer_library};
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
        binding_values: &VarDictionary,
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
            renderer_library: resolve_renderer_library(),
            cache_root: resolve_cache_root(),
            bindings: read_current_bindings(binding_values),
        }
    }
}
