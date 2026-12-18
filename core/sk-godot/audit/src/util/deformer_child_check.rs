use godot::classes::Node;
use godot::obj::Gd;
use sk_godot_scriptvalue::util::GdExt;

pub(crate) fn has_child_deformer(mesh: &Gd<Node>) -> bool {
    mesh.get_children()
        .iter_shared()
        .any(|child| child.is_sk_class("SKDeformer"))
}
