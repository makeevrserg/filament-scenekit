use crate::model::{BindingSync, BindingSyncTarget};
use crate::util::select_option;
use godot::builtin::Variant;
use sk_godot_hud::util::read_preview_value;

impl BindingSync {
    pub(crate) fn apply(&self) {
        if !self.scene.is_instance_valid() {
            return;
        }
        match &self.target {
            BindingSyncTarget::Number {
                default,
                slider,
                is_updating,
            } => {
                if !slider.is_instance_valid() {
                    return;
                }
                let current = read_preview_value(&self.scene, &self.id, default.clone())
                    .try_to_relaxed::<f64>()
                    .unwrap_or(0.0);
                let mut slider = slider.clone();
                is_updating.set(true);
                slider.set_value(current);
                is_updating.set(false);
            }
            BindingSyncTarget::Bool { default, check } => {
                if !check.is_instance_valid() {
                    return;
                }
                let value = read_preview_value(&self.scene, &self.id, default.clone());
                let current = value.booleanize();
                let mut check = check.clone();
                check.set_pressed_no_signal(current);
            }
            BindingSyncTarget::Enum { options, picker } => {
                if !picker.is_instance_valid() {
                    return;
                }
                let selected = read_preview_value(&self.scene, &self.id, Variant::nil())
                    .stringify()
                    .to_string();
                let mut picker = picker.clone();
                select_option(&mut picker, options, &selected);
            }
        }
    }
}
