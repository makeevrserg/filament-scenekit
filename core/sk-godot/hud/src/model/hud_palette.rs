use godot::builtin::Color;

pub(crate) struct HudPalette;

impl HudPalette {
    pub(crate) const GLASS: Color = Color::from_rgba(0.075, 0.082, 0.102, 0.88);
    pub(crate) const GLASS_BORDER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.11);
    pub(crate) const CARD: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.045);
    pub(crate) const CARD_BORDER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.07);
    pub(crate) const BUTTON: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.075);
    pub(crate) const BUTTON_HOVER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.14);
    pub(crate) const BUTTON_PRESSED: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.22);
    pub(crate) const ACCENT: Color = Color::from_rgba(0.24, 0.54, 0.98, 0.95);
    pub(crate) const ACCENT_HOVER: Color = Color::from_rgba(0.32, 0.61, 1.0, 1.0);
    pub(crate) const ACCENT_SOFT: Color = Color::from_rgba(0.24, 0.54, 0.98, 0.24);
    pub(crate) const TEXT: Color = Color::from_rgba(0.94, 0.95, 0.98, 1.0);
    pub(crate) const MUTED: Color = Color::from_rgba(0.60, 0.66, 0.76, 1.0);
}
