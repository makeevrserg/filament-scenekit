use crate::model::SceneContent;
use godot::builtin::{Array, VarDictionary};
use godot::classes::{Node, Node3D};
use godot::obj::Gd;
use sk_godot_audit::model::AuditedScene;
use sk_godot_binding::resource::SkBinding;
use sk_godot_binding::util::seed_binding_values;

pub(crate) fn read_scene_content(node: &Gd<Node3D>) -> Option<SceneContent> {
    if !node.is_class("SKScene") {
        return None;
    }
    let bindings: Array<Option<Gd<SkBinding>>> =
        node.get("bindings").try_to().unwrap_or_default();
    let current: VarDictionary = node.get("preview_values").try_to().unwrap_or_default();
    let mut binding_values = current.duplicate_shallow();
    seed_binding_values(&bindings, &mut binding_values);
    Some(SceneContent {
        animation_player: node.get("animation_player").try_to().unwrap_or_default(),
        active_camera: node.get("active_camera").try_to().unwrap_or_default(),
        bindings,
        binding_values,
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
