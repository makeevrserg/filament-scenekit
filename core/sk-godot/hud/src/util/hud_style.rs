use crate::model::HudPalette;
use godot::builtin::{Color, Side};
use godot::classes::control::FocusMode;
use godot::classes::image::Format;
use godot::classes::{Button, HSlider, Image, ImageTexture, StyleBoxFlat};
use godot::obj::{Gd, NewAlloc, NewGd};

pub(crate) fn build_hud_box(
    background: Color,
    border: Color,
    radius: i32,
    pad_x: f32,
    pad_y: f32,
) -> Gd<StyleBoxFlat> {
    let mut style = StyleBoxFlat::new_gd();
    style.set_bg_color(background);
    style.set_border_color(border);
    style.set_border_width_all(if border.a > 0.0 { 1 } else { 0 });
    style.set_corner_radius_all(radius);
    style.set_content_margin(Side::LEFT, pad_x);
    style.set_content_margin(Side::RIGHT, pad_x);
    style.set_content_margin(Side::TOP, pad_y);
    style.set_content_margin(Side::BOTTOM, pad_y);
    style
}

pub(crate) fn build_pill_button(label_text: &str, is_accent: bool) -> Gd<Button> {
    let mut button = Button::new_alloc();
    button.set_text(label_text);
    button.set_focus_mode(FocusMode::NONE);
    button.add_theme_font_size_override("font_size", 12);
    button.add_theme_color_override("font_color", HudPalette::TEXT);
    for name in [
        "font_hover_color",
        "font_pressed_color",
        "font_hover_pressed_color",
    ] {
        button.add_theme_color_override(name, Color::WHITE);
    }
    let transparent = Color::from_rgba(0.0, 0.0, 0.0, 0.0);
    let styles = if is_accent {
        [
            build_hud_box(HudPalette::ACCENT, HudPalette::ACCENT_HOVER, 14, 12.0, 6.0),
            build_hud_box(HudPalette::ACCENT_HOVER, Color::WHITE, 14, 12.0, 6.0),
            build_hud_box(HudPalette::ACCENT, HudPalette::ACCENT_HOVER, 14, 12.0, 6.0),
            build_hud_box(HudPalette::ACCENT_HOVER, Color::WHITE, 14, 12.0, 6.0),
        ]
    } else {
        [
            build_hud_box(HudPalette::BUTTON, transparent, 14, 10.0, 6.0),
            build_hud_box(HudPalette::BUTTON_HOVER, HudPalette::GLASS_BORDER, 14, 10.0, 6.0),
            build_hud_box(HudPalette::ACCENT, HudPalette::ACCENT_HOVER, 14, 10.0, 6.0),
            build_hud_box(HudPalette::ACCENT_HOVER, Color::WHITE, 14, 10.0, 6.0),
        ]
    };
    let names = ["normal", "hover", "pressed", "hover_pressed"];
    for (name, style) in names.into_iter().zip(styles.iter()) {
        button.add_theme_stylebox_override(name, style);
    }
    button
}

pub(crate) fn build_circle_texture(diameter: i32, tint: Color) -> Option<Gd<ImageTexture>> {
    let mut image = Image::create_empty(diameter, diameter, false, Format::RGBA8)?;
    let center = f64::from(diameter - 1) * 0.5;
    let radius = f64::from(diameter) * 0.5 - 0.8;
    for y in 0..diameter {
        for x in 0..diameter {
            let (dx, dy) = (f64::from(x) - center, f64::from(y) - center);
            let distance = dx.hypot(dy);
            let edge = radius - distance + 0.7;
            let alpha = edge.clamp(0.0, 1.0) as f32;
            image.set_pixel(x, y, Color::from_rgba(tint.r, tint.g, tint.b, tint.a * alpha));
        }
    }
    ImageTexture::create_from_image(&image)
}

fn build_track_style(color: Color) -> Gd<StyleBoxFlat> {
    let mut style = StyleBoxFlat::new_gd();
    style.set_bg_color(color);
    style.set_corner_radius_all(3);
    style.set_content_margin(Side::TOP, 2.0);
    style.set_content_margin(Side::BOTTOM, 2.0);
    style
}

pub(crate) fn style_slider(
    slider: &mut Gd<HSlider>,
    knob: Option<&Gd<ImageTexture>>,
    knob_highlight: Option<&Gd<ImageTexture>>,
) {
    slider.add_theme_stylebox_override(
        "slider",
        &build_track_style(Color::from_rgba(1.0, 1.0, 1.0, 0.14)),
    );
    slider.add_theme_stylebox_override("grabber_area", &build_track_style(HudPalette::ACCENT));
    slider.add_theme_stylebox_override(
        "grabber_area_highlight",
        &build_track_style(HudPalette::ACCENT_HOVER),
    );
    if let Some(knob) = knob {
        slider.add_theme_icon_override("grabber", knob);
    }
    if let Some(knob_highlight) = knob_highlight {
        slider.add_theme_icon_override("grabber_highlight", knob_highlight);
    }
}
