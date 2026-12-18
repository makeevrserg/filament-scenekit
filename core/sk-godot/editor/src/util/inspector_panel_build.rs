use crate::model::{AuditView, AuditViewParts};
use crate::util::{find_category_stylebox, find_editor_color, find_editor_icon, scale_pixels};
use godot::builtin::Color;
use godot::classes::control::SizeFlags;
use godot::classes::{
    Button, Control, GridContainer, HBoxContainer, Label, PanelContainer, VBoxContainer,
};
use godot::global::HorizontalAlignment;
use godot::obj::{Gd, NewAlloc};

pub(crate) fn build_category_banner(title_text: &str) -> Gd<PanelContainer> {
    let mut panel = PanelContainer::new_alloc();
    if let Some(style) = find_category_stylebox() {
        panel.add_theme_stylebox_override("panel", &style);
    }
    let mut label = Label::new_alloc();
    label.set_text(title_text);
    label.set_horizontal_alignment(HorizontalAlignment::CENTER);
    panel.add_child(&label);
    panel
}

pub(crate) fn build_action_button(label_text: &str, icon_name: &str) -> Gd<Button> {
    let mut button = Button::new_alloc();
    button.set_text(label_text);
    button.set_button_icon(find_editor_icon(icon_name).as_ref());
    button.set_h_size_flags(SizeFlags::EXPAND_FILL);
    button.set_clip_text(true);
    button
}

pub(crate) fn build_button_grid(scale: f32) -> Gd<GridContainer> {
    let mut grid = GridContainer::new_alloc();
    grid.set_columns(2);
    grid.add_theme_constant_override("h_separation", scale_pixels(4.0, scale));
    grid.add_theme_constant_override("v_separation", scale_pixels(4.0, scale));
    grid
}

pub(crate) fn build_property_row(
    label_text: &str,
    mut editor_control: Gd<Control>,
) -> Gd<HBoxContainer> {
    let mut row = HBoxContainer::new_alloc();
    let mut label = Label::new_alloc();
    label.set_text(label_text);
    label.set_clip_text(true);
    label.set_h_size_flags(SizeFlags::EXPAND_FILL);
    label.set_stretch_ratio(0.85);
    label.add_theme_color_override(
        "font_color",
        find_editor_color("property_color").unwrap_or(Color::from_rgb(0.8, 0.8, 0.8)),
    );
    row.add_child(&label);
    editor_control.set_h_size_flags(SizeFlags::EXPAND_FILL);
    editor_control.set_stretch_ratio(1.0);
    row.add_child(&editor_control);
    row
}

pub(crate) fn set_play_button_state(button: &mut Gd<Button>, is_playing: bool) {
    button.set_pressed_no_signal(is_playing);
    button.set_text(if is_playing { "Pause" } else { "Play" });
    let icon = find_editor_icon(if is_playing { "Pause" } else { "Play" });
    button.set_button_icon(icon.as_ref());
}

pub(crate) fn build_audit_view(scale: f32) -> AuditViewParts {
    let mut budget_toggle = Button::new_alloc();
    budget_toggle.set_text_alignment(HorizontalAlignment::LEFT);
    budget_toggle.set_h_size_flags(SizeFlags::EXPAND_FILL);
    budget_toggle.set_clip_text(true);
    let mut budget_body = VBoxContainer::new_alloc();
    budget_body.set_visible(false);
    budget_body.add_theme_constant_override("separation", scale_pixels(6.0, scale));
    let mut summary_grid = GridContainer::new_alloc();
    summary_grid.set_columns(2);
    summary_grid.add_theme_constant_override("h_separation", scale_pixels(8.0, scale));
    summary_grid.add_theme_constant_override("v_separation", scale_pixels(2.0, scale));
    budget_body.add_child(&summary_grid);
    let mut findings_box = VBoxContainer::new_alloc();
    findings_box.add_theme_constant_override("separation", scale_pixels(4.0, scale));
    budget_body.add_child(&findings_box);
    AuditViewParts {
        view: AuditView {
            budget_toggle,
            summary_grid,
            findings_box,
        },
        budget_body,
    }
}
