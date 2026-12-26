use godot::classes::ProjectSettings;
use godot::obj::Singleton;
use std::path::PathBuf;

const HIDDEN_DATA_SETTING: &str = "application/config/use_hidden_project_data_directory";

pub(crate) fn resolve_cache_root() -> PathBuf {
    let settings = ProjectSettings::singleton();
    let is_hidden = settings.get_setting(HIDDEN_DATA_SETTING).booleanize();
    let data_dir = if is_hidden { ".godot" } else { "godot" };
    let global = settings.globalize_path(&format!("res://{data_dir}/scenekit/filament"));
    PathBuf::from(global.to_string())
}
