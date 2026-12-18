use godot::classes::{HBoxContainer, PanelContainer, VBoxContainer};
use godot::obj::Gd;

pub(crate) struct HudCard {
    pub(crate) card: Gd<PanelContainer>,
    pub(crate) content: Gd<VBoxContainer>,
    pub(crate) header: Gd<HBoxContainer>,
}
