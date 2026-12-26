use godot::classes::ProjectSettings;
use godot::obj::Singleton;
use std::path::PathBuf;

const RENDERER_LIBRARY: &str = "res://addons/scenekit/bin/macos/libSceneKitEmbed.dylib";

pub fn resolve_renderer_library() -> PathBuf {
    let global = ProjectSettings::singleton().globalize_path(RENDERER_LIBRARY);
    PathBuf::from(global.to_string())
}
