use godot::classes::Node3D;
use godot::obj::Gd;
use sk_godot_scriptvalue::util::GdExt;

pub(crate) fn classify_node_kind(node: &Gd<Node3D>) -> &'static str {
    if node.is_sk_class("SKMesh") {
        return "mesh";
    }
    if node.is_sk_class("SKCloner") {
        return "cloner";
    }
    if node.is_sk_class("SKEffector") {
        return "effector";
    }
    if node.is_sk_class("SKField") {
        return "field";
    }
    if node.is_sk_class("SKLight") {
        return "light";
    }
    if node.is_sk_class("SKLSystem") {
        return "lsystem";
    }
    if node.is_sk_class("SKDeformer") {
        return "deformer";
    }
    if node.is_class("Camera3D") {
        return "camera";
    }
    "group"
}
