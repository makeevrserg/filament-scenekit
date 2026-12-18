use godot::builtin::Variant;
use godot::classes::{CheckBox, EditorSpinSlider, Node3D, OptionButton};
use godot::obj::Gd;
use std::cell::Cell;
use std::rc::Rc;

pub(crate) struct BindingSync {
    pub(crate) scene: Gd<Node3D>,
    pub(crate) id: String,
    pub(crate) target: BindingSyncTarget,
}

pub(crate) enum BindingSyncTarget {
    Number {
        default: Variant,
        slider: Gd<EditorSpinSlider>,
        is_updating: Rc<Cell<bool>>,
    },
    Bool {
        default: Variant,
        check: Gd<CheckBox>,
    },
    Enum {
        options: Vec<String>,
        picker: Gd<OptionButton>,
    },
}
