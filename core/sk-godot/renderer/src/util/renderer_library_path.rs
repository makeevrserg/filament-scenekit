use godot::builtin::GString;
use godot::classes::ProjectSettings;
use godot::obj::Singleton;
use std::env::consts::OS;
use std::path::PathBuf;

pub fn resolve_renderer_library() -> PathBuf {
    let resource = GString::from(&format!("res://addons/scenekit/bin/{OS}/renderer"));
    let global = ProjectSettings::singleton().globalize_path(&resource);
    PathBuf::from(global.to_string())
}
