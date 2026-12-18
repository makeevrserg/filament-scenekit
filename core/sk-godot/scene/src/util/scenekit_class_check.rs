use godot::classes::Object;
use godot::obj::{Gd, Inherits};
use sk_godot_scriptvalue::util::GdExt;

pub fn is_scenekit_class<T: Inherits<Object>>(object: &Gd<T>, class_name: &str) -> bool {
    object.upcast_ref::<Object>().is_class(class_name) || object.is_sk_class(class_name)
}
