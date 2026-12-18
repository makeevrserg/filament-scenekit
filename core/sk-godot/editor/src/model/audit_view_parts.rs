use crate::model::AuditView;
use godot::classes::VBoxContainer;
use godot::obj::Gd;

pub(crate) struct AuditViewParts {
    pub(crate) view: AuditView,
    pub(crate) budget_body: Gd<VBoxContainer>,
}
