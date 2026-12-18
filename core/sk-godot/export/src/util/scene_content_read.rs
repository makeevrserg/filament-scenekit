use crate::model::SceneContent;
use godot::classes::{Node, Node3D};
use godot::obj::Gd;
use sk_godot_audit::model::AuditedScene;

pub(crate) fn read_scene_content(node: &Gd<Node3D>) -> Option<SceneContent> {
    if !node.is_class("SKScene") {
        return None;
    }
    Some(SceneContent {
        animation_player: node.get("animation_player").try_to().unwrap_or_default(),
        active_camera: node.get("active_camera").try_to().unwrap_or_default(),
        bindings: node.get("bindings").try_to().unwrap_or_default(),
        events: node.get("events").try_to().unwrap_or_default(),
        layers: node.get("state_machine").try_to().unwrap_or_default(),
        graph: node.get("bindings_graph").try_to().ok(),
        environment: node.get("environment").try_to().ok(),
        render: node.get("render").try_to().ok(),
        materials: node.get("materials").try_to().unwrap_or_default(),
    })
}

pub(crate) fn build_audited_scene(content: &SceneContent, node: &Gd<Node3D>) -> AuditedScene {
    AuditedScene {
        node: node.clone().upcast::<Node>(),
        environment: content.environment.clone(),
        render: content.render.clone(),
        materials: content.materials.clone(),
        graph: content.graph.clone(),
    }
}
