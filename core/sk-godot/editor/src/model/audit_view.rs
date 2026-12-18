use godot::classes::{Button, GridContainer, VBoxContainer};
use godot::obj::Gd;

pub(crate) struct AuditView {
    pub(crate) budget_toggle: Gd<Button>,
    pub(crate) summary_grid: Gd<GridContainer>,
    pub(crate) findings_box: Gd<VBoxContainer>,
}
