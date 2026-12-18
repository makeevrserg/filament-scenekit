use godot::builtin::PackedStringArray;
use godot::classes::Node;
use godot::obj::Gd;

pub trait BlockWarnings {
    fn warnings(&self, block: &Gd<Node>) -> PackedStringArray;
}
