use crate::api::HudScene;
use crate::model::BindingInfo;
use godot::builtin::Variant;
use godot::classes::{Button, HSlider, OptionButton, SpinBox};
use godot::obj::Gd;
use std::cell::Cell;
use std::rc::Rc;

pub(crate) struct BindingSync {
    pub(crate) source: Rc<dyn HudScene>,
    pub(crate) id: String,
    pub(crate) target: BindingSyncTarget,
}

pub(crate) enum BindingSyncTarget {
    Number {
        default: Variant,
        spin: Gd<SpinBox>,
        slider: Gd<HSlider>,
        is_updating: Rc<Cell<bool>>,
    },
    Bool {
        default: Variant,
        toggle: Gd<Button>,
    },
    Enum {
        binding: BindingInfo,
        options: Vec<String>,
        picker: Gd<OptionButton>,
    },
}
