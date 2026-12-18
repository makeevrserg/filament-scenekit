use crate::model::AuditedScene;
use godot::classes::Node;
use godot::obj::Gd;

pub(crate) fn read_audited_scene(node: &Gd<Node>) -> AuditedScene {
    AuditedScene {
        node: node.clone(),
        environment: node.get("environment").try_to().ok(),
        render: node.get("render").try_to().ok(),
        materials: node.get("materials").try_to().unwrap_or_default(),
        graph: node.get("bindings_graph").try_to().ok(),
    }
}
