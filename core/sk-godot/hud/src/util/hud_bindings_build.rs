use crate::model::{BindingInfo, HudCard, HudPalette, LayersCard, NumberRange};
use crate::node::HudKnobs;
use crate::util::{build_hud_box, style_slider};
use godot::builtin::Vector2;
use godot::classes::control::{FocusMode, SizeFlags};
use godot::classes::text_server::AutowrapMode;
use godot::classes::{
    Button, HBoxContainer, HSlider, Label, PanelContainer, SpinBox, VBoxContainer,
};
use godot::obj::{Gd, NewAlloc};
use sk_godot_scriptvalue::util::GdExt;

pub(crate) fn build_binding_label(text: &str) -> Gd<Label> {
    let mut label = Label::new_alloc();
    label.set_text(text);
    label.set_h_size_flags(SizeFlags::EXPAND_FILL);
    label.add_theme_font_size_override("font_size", 12);
    label.add_theme_color_override("font_color", HudPalette::TEXT);
    label
}

pub(crate) fn read_float_property(binding: &BindingInfo, name: &str) -> f64 {
    binding
        .object
        .read_property(name)
        .try_to_relaxed::<f64>()
        .unwrap_or(0.0)
}

pub(crate) fn build_number_spin(range: &NumberRange, initial: f64) -> Gd<SpinBox> {
    let mut spin = SpinBox::new_alloc();
    spin.set_min(range.spin_min);
    spin.set_max(range.spin_max);
    spin.set_step(0.001);
    spin.set_allow_greater(!range.has_range);
    spin.set_allow_lesser(!range.has_range);
    spin.set_custom_minimum_size(Vector2::new(78.0, 24.0));
    spin.set_value(initial);
    if let Some(mut edit) = spin.get_line_edit() {
        edit.add_theme_font_size_override("font_size", 12);
        edit.add_theme_color_override("font_color", HudPalette::TEXT);
        let normal = build_hud_box(
            godot::builtin::Color::from_rgba(0.03, 0.035, 0.045, 0.9),
            HudPalette::CARD_BORDER,
            6,
            6.0,
            2.0,
        );
        let focus = build_hud_box(
            godot::builtin::Color::from_rgba(0.03, 0.035, 0.045, 0.95),
            HudPalette::ACCENT,
            6,
            6.0,
            2.0,
        );
        edit.add_theme_stylebox_override("normal", &normal);
        edit.add_theme_stylebox_override("focus", &focus);
    }
    spin
}

pub(crate) fn build_number_slider(range: &NumberRange, initial: f64, knobs: &HudKnobs) -> Gd<HSlider> {
    let mut slider = HSlider::new_alloc();
    slider.set_focus_mode(FocusMode::NONE);
    slider.set_min(range.slider_min);
    slider.set_max(range.slider_max);
    slider.set_step(range.step);
    slider.set_value(initial.clamp(range.slider_min, range.slider_max));
    slider.set_h_size_flags(SizeFlags::EXPAND_FILL);
    style_slider(&mut slider, knobs.knob.as_ref(), knobs.knob_highlight.as_ref());
    slider
}

pub(crate) fn build_card(heading: &str) -> HudCard {
    let mut card = PanelContainer::new_alloc();
    card.add_theme_stylebox_override(
        "panel",
        &build_hud_box(HudPalette::CARD, HudPalette::CARD_BORDER, 10, 10.0, 10.0),
    );
    let mut content = VBoxContainer::new_alloc();
    content.add_theme_constant_override("separation", 8);
    card.add_child(&content);
    let mut header = HBoxContainer::new_alloc();
    let mut label = Label::new_alloc();
    label.set_text(heading);
    label.set_h_size_flags(SizeFlags::EXPAND_FILL);
    label.add_theme_font_size_override("font_size", 10);
    label.add_theme_color_override("font_color", HudPalette::MUTED);
    header.add_child(&label);
    content.add_child(&header);
    HudCard {
        card,
        content,
        header,
    }
}

pub(crate) fn build_layers_card() -> LayersCard {
    let mut card = PanelContainer::new_alloc();
    card.add_theme_stylebox_override(
        "panel",
        &build_hud_box(HudPalette::CARD, HudPalette::CARD_BORDER, 10, 10.0, 8.0),
    );
    let mut content = VBoxContainer::new_alloc();
    content.add_theme_constant_override("separation", 6);
    card.add_child(&content);
    let mut toggle = Button::new_alloc();
    toggle.set_text("▸  State Machine");
    toggle.set_flat(true);
    toggle.set_text_alignment(godot::global::HorizontalAlignment::LEFT);
    toggle.set_focus_mode(FocusMode::NONE);
    toggle.add_theme_font_size_override("font_size", 11);
    toggle.add_theme_color_override("font_color", HudPalette::MUTED);
    toggle.add_theme_color_override("font_hover_color", HudPalette::TEXT);
    content.add_child(&toggle);
    let mut label = Label::new_alloc();
    label.set_visible(false);
    label.set_autowrap_mode(AutowrapMode::WORD_SMART);
    label.add_theme_font_size_override("font_size", 11);
    label.add_theme_color_override(
        "font_color",
        godot::builtin::Color::from_rgba(0.74, 0.81, 0.90, 1.0),
    );
    content.add_child(&label);
    LayersCard {
        card,
        toggle,
        label,
    }
}
