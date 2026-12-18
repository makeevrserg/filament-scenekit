use crate::util::{count_severity, find_editor_color, find_editor_icon, format_count};
use godot::builtin::{Color, VarDictionary};
use godot::classes::control::SizeFlags;
use godot::classes::{Button, GridContainer, Label, Node};
use godot::obj::{Gd, NewAlloc};
use sk_godot_manifest::util::ManifestReadExt;

pub(crate) fn update_budget_toggle(toggle: &mut Gd<Button>, audit: &VarDictionary, is_expanded: bool) {
    let icon = if is_expanded {
        "GuiTreeArrowDown"
    } else {
        "GuiTreeArrowRight"
    };
    toggle.set_button_icon(find_editor_icon(icon).as_ref());
    let findings = audit.read_sections("findings");
    let high = count_severity(&findings, "HIGH");
    let medium = count_severity(&findings, "MED");
    let total = findings.len();
    if total == 0 {
        toggle.set_text("Mobile Budget  —  Clean");
        toggle.remove_theme_color_override("font_color");
    } else if high > 0 {
        toggle.set_text(&format!("Mobile Budget  —  {high} high, {total} total"));
        toggle.add_theme_color_override(
            "font_color",
            find_editor_color("error_color").unwrap_or(Color::from_rgb(1.0, 0.45, 0.38)),
        );
    } else if medium > 0 {
        toggle.set_text(&format!("Mobile Budget  —  {total} warnings"));
        toggle.add_theme_color_override(
            "font_color",
            find_editor_color("warning_color").unwrap_or(Color::from_rgb(1.0, 0.8, 0.35)),
        );
    } else {
        toggle.set_text(&format!("Mobile Budget  —  {total} notes"));
        toggle.remove_theme_color_override("font_color");
    }
}

pub(crate) fn clear_children(parent: &mut Gd<impl godot::obj::Inherits<Node>>) {
    let mut node = parent.clone().upcast::<Node>();
    for mut child in node.get_children().iter_shared() {
        node.remove_child(&child);
        child.queue_free();
    }
}

fn add_summary_row(grid: &mut Gd<GridContainer>, label_text: &str, value_text: &str) {
    let mut key = Label::new_alloc();
    key.set_text(label_text);
    key.set_h_size_flags(SizeFlags::EXPAND_FILL);
    key.add_theme_color_override(
        "font_color",
        find_editor_color("property_color").unwrap_or(Color::from_rgb(0.75, 0.75, 0.75)),
    );
    let mut value = Label::new_alloc();
    value.set_text(value_text);
    value.set_h_size_flags(SizeFlags::EXPAND_FILL);
    grid.add_child(&key);
    grid.add_child(&value);
}

pub(crate) fn add_summary_rows(grid: &mut Gd<GridContainer>, summary: &VarDictionary) {
    let count = |key: &str| summary.read_number(key, 0.0) as i64;
    add_summary_row(grid, "Static tris", &format_count(count("static_tris")));
    add_summary_row(grid, "Cloner tris", &format_count(count("cloner_tris")));
    let gpu = count("gpu_instances");
    let cpu = count("cpu_instances");
    if gpu > 0 || cpu > 0 {
        let text = format!("{} GPU / {} CPU", format_count(gpu), format_count(cpu));
        add_summary_row(grid, "Instances", &text);
    }
    add_summary_row(grid, "Dynamic lights", &count("light_count").to_string());
    let astc_mb = summary.read_number("est_astc_bytes", 0.0) / (1024.0 * 1024.0);
    let astc = format!("~{astc_mb:.1} MB ({})", count("texture_count"));
    add_summary_row(grid, "ASTC textures", &astc);
    let octaves = count("max_frag_octaves");
    if octaves > 0 {
        add_summary_row(grid, "Max frag noise", &format!("{octaves} oct"));
    }
}
