use godot::classes::{Button, Label, PanelContainer};
use godot::obj::Gd;

pub(crate) struct LayersCard {
    pub(crate) card: Gd<PanelContainer>,
    pub(crate) toggle: Gd<Button>,
    pub(crate) label: Gd<Label>,
}
