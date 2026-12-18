use godot::builtin::NodePath;
use godot::classes::Node3D;
use godot::obj::Gd;

pub(crate) fn resolve_root_path(root: Option<&Gd<Node3D>>, node: &Gd<Node3D>) -> NodePath {
    root.map(|root| root.get_path_to(node)).unwrap_or_default()
}
