use crate::file::ensure_executable;
use crate::model::ToolResolution;
use godot::builtin::GString;
use godot::classes::{Os, ProjectSettings};
use godot::obj::{Gd, Singleton};
use std::env::consts::{EXE_SUFFIX, OS};
use std::path::PathBuf;

pub(crate) struct ResolveExportToolUseCase {
    project_settings: Gd<ProjectSettings>,
    os: Gd<Os>,
}

impl ResolveExportToolUseCase {
    pub(crate) fn new() -> Self {
        Self {
            project_settings: ProjectSettings::singleton(),
            os: Os::singleton(),
        }
    }

    fn build_global_path(&self, path: &GString) -> PathBuf {
        let global = self.project_settings.globalize_path(path);
        PathBuf::from(global.to_string())
    }

    fn build_bundled_tool_path(&self, name: &str) -> PathBuf {
        let resource = format!("res://addons/scenekit/bin/{OS}/tools/{name}{EXE_SUFFIX}");
        self.build_global_path(&GString::from(&resource))
    }

    fn find_setting_tool_path(&self, name: &str) -> Option<PathBuf> {
        let setting = GString::from(&format!("scenekit/export/{name}_path"));
        if !self.project_settings.has_setting(&setting) {
            return None;
        }
        let value = self.project_settings.get_setting(&setting).stringify();
        if value.is_empty() {
            return None;
        }
        Some(self.build_global_path(&value))
    }

    fn find_environment_tool_path(&self, name: &str) -> Option<PathBuf> {
        let variable = format!("SCENEKIT_{}", name.to_uppercase());
        let value = self.os.get_environment(&variable);
        if value.is_empty() {
            return None;
        }
        Some(PathBuf::from(value.to_string()))
    }

    fn find_root_tool_path(&self, name: &str) -> Option<PathBuf> {
        let root = self.os.get_environment("SCENEKIT_ROOT");
        if root.is_empty() {
            return None;
        }
        let bin = PathBuf::from(root.to_string()).join("tools/filament/bin");
        Some(bin.join(format!("{name}{EXE_SUFFIX}")))
    }

    pub(crate) fn invoke(&self, name: &str) -> ToolResolution {
        let bundled = self.build_bundled_tool_path(name);
        if bundled.is_file() {
            return match ensure_executable(&bundled) {
                Ok(()) => ToolResolution::Found { path: bundled },
                Err(error) => ToolResolution::Missing {
                    message: format!(
                        "{name} at {} is not executable and chmod +x failed: {error}",
                        bundled.display()
                    ),
                },
            };
        }
        let mut tried = vec![bundled.display().to_string()];
        let candidates = [
            self.find_setting_tool_path(name),
            self.find_environment_tool_path(name),
            self.find_root_tool_path(name),
        ];
        for candidate in candidates.into_iter().flatten() {
            if candidate.is_file() {
                return ToolResolution::Found { path: candidate };
            }
            tried.push(candidate.display().to_string());
        }
        let variable = format!("SCENEKIT_{}", name.to_uppercase());
        ToolResolution::Missing {
            message: format!(
                "{name} not found (tried {}): set the project setting scenekit/export/{name}_path or the {variable} environment variable",
                tried.join(", ")
            ),
        }
    }
}
