use godot::builtin::Color;
use godot::classes::{Control, EditorInterface, StyleBox, Texture2D};
use godot::obj::{Gd, Singleton};

pub(crate) fn find_editor_base() -> Option<Gd<Control>> {
    EditorInterface::singleton().get_base_control()
}

pub(crate) fn find_editor_icon(icon_name: &str) -> Option<Gd<Texture2D>> {
    let base = find_editor_base()?;
    if !base.has_theme_icon_ex(icon_name).theme_type("EditorIcons").done() {
        return None;
    }
    base.get_theme_icon_ex(icon_name)
        .theme_type("EditorIcons")
        .done()
}

pub(crate) fn find_editor_color(color_name: &str) -> Option<Color> {
    let base = find_editor_base()?;
    if !base.has_theme_color_ex(color_name).theme_type("Editor").done() {
        return None;
    }
    Some(base.get_theme_color_ex(color_name).theme_type("Editor").done())
}

pub(crate) fn find_category_stylebox() -> Option<Gd<StyleBox>> {
    let base = find_editor_base()?;
    let has_stylebox = base
        .has_theme_stylebox_ex("bg")
        .theme_type("EditorInspectorCategory")
        .done();
    if !has_stylebox {
        return None;
    }
    base.get_theme_stylebox_ex("bg")
        .theme_type("EditorInspectorCategory")
        .done()
}

pub(crate) fn select_severity_color(severity: &str) -> Color {
    match severity {
        "HIGH" => find_editor_color("error_color").unwrap_or(Color::from_rgb(1.0, 0.45, 0.38)),
        "MED" => find_editor_color("warning_color").unwrap_or(Color::from_rgb(1.0, 0.8, 0.35)),
        _ => find_editor_color("accent_color").unwrap_or(Color::from_rgb(0.68, 0.8, 0.95)),
    }
}
